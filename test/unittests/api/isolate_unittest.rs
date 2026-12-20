// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/isolate-unittest.cc

use crate::imports::strcmp;
use crate::include::libplatform::libplatform::message_loop_behavior;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::{CrashKeyId, CrashKeySize, crash_key_size};
use crate::include::v8_context::{Context, Context_BackupIncumbentScope, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope, memory_pressure_level};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_platform::{Platform, Task, task_priority};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_fn_52fc4, __Cr_function_fn_ab8d8};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_21ef, unique_ptr_2944, unique_ptr_2e76, unique_ptr_307d,
    unique_ptr_4d12, unique_ptr_6e62, unique_ptr_91e7, unique_ptr_Allocator, unique_ptr_d161, unique_ptr_d476,
    unique_ptr_d5fe,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_const_i32_string;
use crate::lib::map::multimap_CrashKeyId_string;
use crate::lib::source_location::source_location;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::scavenger::ScopedFullHeapCrashKey;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::PumpMessageLoop;
use crate::test_::unittests::copies::lib::source_location::__Cr_source_location___impl_value_0e8f7;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_usize_usize, CmpHelperNE_mutrtcvoid_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithPlatform, internal_GetTypeId_TestWithIsolate_417_8eb79,
};
use crate::test_::unittests::test_utils::{
    CrashKeyStore, IsolateWrapper, TestWithIsolate, WithDefaultPlatformMixin, kNoCounters,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    CmpHelperSTREQ, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
    pub semaphore_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryPressureTask_vtable {
    pub destroy: unsafe fn(*mut MemoryPressureTask),
    pub delete: unsafe fn(*mut MemoryPressureTask),
    pub Run: unsafe fn(*mut MemoryPressureTask),
}

pub static MemoryPressureTask_VTABLE: rt::Const<(rt::VTable<MemoryPressureTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemoryPressureTask_vtable {
            destroy: MemoryPressureTask::dtor,
            delete: |p0| unsafe {
                MemoryPressureTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: MemoryPressureTask::Run,
        },
    },));

impl MemoryPressureTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, semaphore: *mut Semaphore) -> Self {
        let mut this = Self { base: Task::new(), isolate_: isolate, semaphore_: semaphore };
        this.base.vptr = &raw const MemoryPressureTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Task::dtor(this as *mut Task); }

    /// v8::Task implementation.
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Isolate::MemoryPressureNotification((*this).isolate_, memory_pressure_level::kCritical);
        Semaphore::Signal((*this).semaphore_);
    }
}

/// Check that triggering a memory pressure notification on the isolate thread
/// doesn't request a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_MemoryPressureNotificationForeground_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_MemoryPressureNotificationForeground_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_MemoryPressureNotificationForeground_Test),
    pub delete: unsafe fn(*mut IsolateTest_MemoryPressureNotificationForeground_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_MemoryPressureNotificationForeground_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_MemoryPressureNotificationForeground_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_MemoryPressureNotificationForeground_Test),
    pub Setup: unsafe fn(
        *mut IsolateTest_MemoryPressureNotificationForeground_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_MemoryPressureNotificationForeground_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_MemoryPressureNotificationForeground_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_MemoryPressureNotificationForeground_Test_vtable {
        destroy: IsolateTest_MemoryPressureNotificationForeground_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_MemoryPressureNotificationForeground_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_MemoryPressureNotificationForeground_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_MemoryPressureNotificationForeground_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_MemoryPressureNotificationForeground_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that triggering a memory pressure notification on the isolate thread
        // doesn't request a GC interrupt.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate =
            TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut crate::src::execution::isolate::Isolate;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackGuard::CheckGC(
                    crate::src::execution::isolate::Isolate::stack_guard(i_isolate),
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
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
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
        Isolate::MemoryPressureNotification(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            memory_pressure_level::kCritical,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackGuard::CheckGC(
                    crate::src::execution::isolate::Isolate::stack_guard(i_isolate),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static IsolateTest_MemoryPressureNotificationForeground_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IsolateTest_MemoryPressureNotificationForeground_Test_test_info_() {
    *IsolateTest_MemoryPressureNotificationForeground_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_91e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemoryPressureNotificationForeground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                53,
            ),
            unique_ptr_91e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_MemoryPressureNotificationForeground_Test>>(
                    TestFactoryImpl::<IsolateTest_MemoryPressureNotificationForeground_Test>::internal_new_4ed90(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_MemoryPressureNotificationForeground_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

/// Check that triggering a memory pressure notification on an background thread
/// requests a GC interrupt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_MemoryPressureNotificationBackground_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_MemoryPressureNotificationBackground_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_MemoryPressureNotificationBackground_Test),
    pub delete: unsafe fn(*mut IsolateTest_MemoryPressureNotificationBackground_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_MemoryPressureNotificationBackground_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_MemoryPressureNotificationBackground_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_MemoryPressureNotificationBackground_Test),
    pub Setup: unsafe fn(
        *mut IsolateTest_MemoryPressureNotificationBackground_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_MemoryPressureNotificationBackground_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_MemoryPressureNotificationBackground_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_MemoryPressureNotificationBackground_Test_vtable {
        destroy: IsolateTest_MemoryPressureNotificationBackground_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_MemoryPressureNotificationBackground_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_MemoryPressureNotificationBackground_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_MemoryPressureNotificationBackground_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_MemoryPressureNotificationBackground_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that triggering a memory pressure notification on an background thread
        // requests a GC interrupt.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let i_isolate =
            TestWithIsolate::isolate(this as *const TestWithIsolate) as *mut crate::src::execution::isolate::Isolate;
        rt::local!(semaphore, Semaphore);
        Semaphore::ctor(semaphore, 0);
        let _semaphore = rt::guard(semaphore);
        Platform::PostTaskOnWorkerThread(
            V8::GetCurrentPlatform(),
            task_priority::kUserVisible,
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<MemoryPressureTask>(
                &mut rt::scoped(make_unique_T_712::<MemoryPressureTask>(MemoryPressureTask::new(
                    TestWithIsolate::isolate(this as *const TestWithIsolate),
                    semaphore,
                )))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0e8f7.p() }),
        );
        Semaphore::Wait(semaphore);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(StackGuard::CheckGC(
                    crate::src::execution::isolate::Isolate::stack_guard(i_isolate),
                )),
                expected_result: true,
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
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate->stack_guard()->CheckGC()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        PumpMessageLoop(
            V8::GetCurrentPlatform(),
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            message_loop_behavior::kDoNotWait,
        );
    }
}

pub static IsolateTest_MemoryPressureNotificationBackground_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IsolateTest_MemoryPressureNotificationBackground_Test_test_info_() {
    *IsolateTest_MemoryPressureNotificationBackground_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MemoryPressureNotificationBackground".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_21ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_MemoryPressureNotificationBackground_Test>>(
                    TestFactoryImpl::<IsolateTest_MemoryPressureNotificationBackground_Test>::internal_new_e79a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_MemoryPressureNotificationBackground_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

/// Check that Isolate::GetIncumbentContext() returns the correct one in basic
/// scenarios.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTest_Basic_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut IncumbentContextTest_Basic_Test),
    pub delete: unsafe fn(*mut IncumbentContextTest_Basic_Test),
    pub SetUp: unsafe fn(*mut IncumbentContextTest_Basic_Test),
    pub TearDown: unsafe fn(*mut IncumbentContextTest_Basic_Test),
    pub TestBody: unsafe fn(*mut IncumbentContextTest_Basic_Test),
    pub Setup: unsafe fn(*mut IncumbentContextTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IncumbentContextTest_Basic_Test_VTABLE: rt::Const<(rt::VTable<IncumbentContextTest_Basic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IncumbentContextTest_Basic_Test_vtable {
            destroy: IncumbentContextTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                IncumbentContextTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IncumbentContextTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IncumbentContextTest_Basic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IncumbentContextTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that Isolate::GetIncumbentContext() returns the correct one in basic
        // scenarios.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut Str = IncumbentContextTest_Basic_Test_TestBody_Lambda_85 { this_: this };
        let Run = IncumbentContextTest_Basic_Test_TestBody_Lambda_88 { Str: &raw mut Str };
        // Set up the test environment; three contexts with getIncumbentGlobal()
        // function.
        let get_incumbent_global = FunctionTemplate::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            IncumbentContextTest_Basic_Test_TestBody_Lambda_99::to_fn(
                &IncumbentContextTest_Basic_Test_TestBody_Lambda_99 { _empty: 0 },
            ),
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
        let global_template = ObjectTemplate::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            c"getIncumbentGlobal".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(get_incumbent_global),
            None_,
        );
        let context_a = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context_b = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context_c = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let global_a = Context::Global(Local::<Context>::op_arrow(&raw const context_a));
        let global_b = Context::Global(Local::<Context>::op_arrow(&raw const context_b));
        let global_c = Context::Global(Local::<Context>::op_arrow(&raw const context_c));
        let security_token =
            IncumbentContextTest_Basic_Test_TestBody_Lambda_85::call(&raw const Str, c"security_token".as_ptr());
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(&raw const context_a),
            Local::<Value>::new_T_373::<String_>(security_token),
        );
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(&raw const context_b),
            Local::<Value>::new_T_373::<String_>(security_token),
        );
        Context::SetSecurityToken(
            Local::<Context>::op_arrow(&raw const context_c),
            Local::<Value>::new_T_373::<String_>(security_token),
        );
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global_a),
            context_a,
            Local::<Value>::new_T_373::<String_>(IncumbentContextTest_Basic_Test_TestBody_Lambda_85::call(
                &raw const Str,
                c"b".as_ptr(),
            )),
            Local::<Value>::new_T_373::<Object>(global_b),
        ));
        Maybe::<bool>::v8_ToChecked_const_dd023(&Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const global_b),
            context_b,
            Local::<Value>::new_T_373::<String_>(IncumbentContextTest_Basic_Test_TestBody_Lambda_85::call(
                &raw const Str,
                c"c".as_ptr(),
            )),
            Local::<Value>::new_T_373::<Object>(global_c),
        ));
        // Test scenario 2: A -> B -> C, then the incumbent is C.
        IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
            &raw const Run,
            context_a,
            c"funcA = function() { return b.funcB(); }".as_ptr(),
        );
        IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
            &raw const Run,
            context_b,
            c"funcB = function() { return c.getIncumbentGlobal(); }".as_ptr(),
        );
        // Without BackupIncumbentScope.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Object, Value>(
                &raw mut gtest_ar,
                c"global_b".as_ptr(),
                c"Run(context_a, \"funcA()\")".as_ptr(),
                &raw const global_b,
                &IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
                    &raw const Run,
                    context_a,
                    c"funcA()".as_ptr(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            // With BackupIncumbentScope.
            rt::local!(backup_incumbent, Context_BackupIncumbentScope);
            Context_BackupIncumbentScope::ctor(backup_incumbent, context_a);
            let _backup_incumbent = rt::guard(backup_incumbent);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Object, Value>(
                    &raw mut gtest_ar,
                    c"global_b".as_ptr(),
                    c"Run(context_a, \"funcA()\")".as_ptr(),
                    &raw const global_b,
                    &IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
                        &raw const Run,
                        context_a,
                        c"funcA()".as_ptr(),
                    ),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        // Test scenario 2: A -> B -> C -> C, then the incumbent is C.
        IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
            &raw const Run,
            context_a,
            c"funcA = function() { return b.funcB(); }".as_ptr(),
        );
        IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
            &raw const Run,
            context_b,
            c"funcB = function() { return c.funcC(); }".as_ptr(),
        );
        IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
            &raw const Run,
            context_c,
            c"funcC = function() { return getIncumbentGlobal(); }".as_ptr(),
        );
        // Without BackupIncumbentScope.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Object, Value>(
                &raw mut gtest_ar,
                c"global_c".as_ptr(),
                c"Run(context_a, \"funcA()\")".as_ptr(),
                &raw const global_c,
                &IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
                    &raw const Run,
                    context_a,
                    c"funcA()".as_ptr(),
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            // With BackupIncumbentScope.
            rt::local!(backup_incumbent, Context_BackupIncumbentScope);
            Context_BackupIncumbentScope::ctor(backup_incumbent, context_a);
            let _backup_incumbent_2 = rt::guard(backup_incumbent);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67::<Object, Value>(
                    &raw mut gtest_ar,
                    c"global_c".as_ptr(),
                    c"Run(context_a, \"funcA()\")".as_ptr(),
                    &raw const global_c,
                    &IncumbentContextTest_Basic_Test_TestBody_Lambda_88::call(
                        &raw const Run,
                        context_a,
                        c"funcA()".as_ptr(),
                    ),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            142,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }
}

pub static IncumbentContextTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IncumbentContextTest_Basic_Test_test_info_() {
    *IncumbentContextTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IncumbentContextTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_6e62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IncumbentContextTest_Basic_Test>>(TestFactoryImpl::<
                    IncumbentContextTest_Basic_Test,
                >::internal_new_477f5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IncumbentContextTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTest_Basic_Test_TestBody_Lambda_85 {
    pub this_: *mut IncumbentContextTest_Basic_Test,
}

impl IncumbentContextTest_Basic_Test_TestBody_Lambda_85 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *const i8) -> Local<String_> {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            TestWithIsolate::isolate((*this).this_ as *const TestWithIsolate),
            s,
            new_string_type::kNormal,
            -1,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTest_Basic_Test_TestBody_Lambda_88 {
    pub Str: *mut IncumbentContextTest_Basic_Test_TestBody_Lambda_85,
}

impl IncumbentContextTest_Basic_Test_TestBody_Lambda_88 {
    #[inline]
    pub unsafe fn call(this: *const Self, context: Local<Context>, script: *const i8) -> Local<Value> {
        rt::local!(scope, Context_Scope);
        Context_Scope::ctor(scope, context);
        let _scope = rt::guard(scope);
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
            Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                context,
                IncumbentContextTest_Basic_Test_TestBody_Lambda_85::call((*this).Str, script),
                std::ptr::null_mut::<ScriptOrigin>(),
            ))),
            context,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncumbentContextTest_Basic_Test_TestBody_Lambda_99 {
    pub _empty: u8,
}

impl IncumbentContextTest_Basic_Test_TestBody_Lambda_99 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let incumbent_context = Isolate::GetIncumbentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Context::Global(Local::<Context>::op_arrow(&raw const incumbent_context)),
        );
    }
}

rt::thread_local! { pub static crash_keys: multimap_CrashKeyId_string => |this: *mut multimap_CrashKeyId_string| unsafe {
    multimap_CrashKeyId_string::ctor(this);
    rt::at_thread_exit!(this);
}; }

pub unsafe fn CrashKeyCallback(id: CrashKeyId, value: *const basic_string<i8>) {
    {
        rt::temp!(t_1, pair_const_i32_string);
        multimap_CrashKeyId_string::insert(crash_keys.p(), {
            pair_const_i32_string::__Cr_ctor_T_string_ref_155_04ce5(t_1.p(), id, value);
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_SetAddCrashKeyCallback_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_SetAddCrashKeyCallback_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test),
    pub delete: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test),
    pub Setup: unsafe fn(*mut IsolateTest_SetAddCrashKeyCallback_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_SetAddCrashKeyCallback_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_SetAddCrashKeyCallback_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_SetAddCrashKeyCallback_Test_vtable {
        destroy: IsolateTest_SetAddCrashKeyCallback_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_SetAddCrashKeyCallback_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_SetAddCrashKeyCallback_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_SetAddCrashKeyCallback_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_SetAddCrashKeyCallback_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        multimap_CrashKeyId_string::__Cr_clear_a7d5e(crash_keys.p());
        Isolate::SetAddCrashKeyCallback(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            Some(CrashKeyCallback),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(multimap_CrashKeyId_string::empty(crash_keys.p())),
                expected_result: true,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_keys.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IsolateTest_SetAddCrashKeyCallback_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsolateTest_SetAddCrashKeyCallback_Test_test_info_() {
    *IsolateTest_SetAddCrashKeyCallback_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2944);
            <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SetAddCrashKeyCallback".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        152,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    152,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    152,
                ),
                unique_ptr_2944::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_SetAddCrashKeyCallback_Test>>(
                        TestFactoryImpl::<IsolateTest_SetAddCrashKeyCallback_Test>::internal_new_e7421(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl IsolateTest_SetAddCrashKeyCallback_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform_IsolateCrashKeys_Test {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform_IsolateCrashKeys_Test_vtable {
    pub destroy: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test),
    pub delete: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test),
    pub SetUp: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test),
    pub TearDown: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test),
    pub TestBody: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test),
    pub Setup: unsafe fn(*mut TestWithPlatform_IsolateCrashKeys_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithPlatform_IsolateCrashKeys_Test_VTABLE: rt::Const<(
    rt::VTable<TestWithPlatform_IsolateCrashKeys_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithPlatform_IsolateCrashKeys_Test_vtable {
        destroy: TestWithPlatform_IsolateCrashKeys_Test::dtor,
        delete: |p0| unsafe {
            TestWithPlatform_IsolateCrashKeys_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestWithPlatform_IsolateCrashKeys_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithPlatform_IsolateCrashKeys_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(crash_key_store, CrashKeyStore);
        CrashKeyStore::ctor(crash_key_store);
        let _crash_key_store = rt::guard(crash_key_store);
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        let heap = crate::src::execution::isolate::Isolate::heap(i_isolate);
        let mut expected_keys_count: usize = 3;
        let mut main_isolate_address = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"v8_isolate_address".as_ptr(), rt::zeroed!(allocator<i8>));
            CrashKeyStore::ValueForKey(&raw mut main_isolate_address, crash_key_store, t_1.live());
        }
        let _main_isolate_address = rt::guard(&raw mut main_isolate_address);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::starts_with(
                    &raw const main_isolate_address,
                    c"0x".as_ptr(),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"main_isolate_address.starts_with(\"0x\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                CrashKeyStore::ValueForKey(t_6.p(), crash_key_store, {
                    <basic_string<i8>>::ctor_0(
                        t_7.p(),
                        c"v8_ro_space_firstpage_address".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_7.live()
                });
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::starts_with(
                        t_6.live(),
                        c"0x".as_ptr(),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.ValueForKey(\"v8_ro_space_firstpage_address\") .starts_with(\"0x\")"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_13, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                CrashKeyStore::ValueForKey(t_12.p(), crash_key_store, {
                    <basic_string<i8>>::ctor_0(
                        t_13.p(),
                        c"v8_old_space_firstpage_address".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_13.live()
                });
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::starts_with(
                        t_12.live(),
                        c"0x".as_ptr(),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_17.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.ValueForKey(\"v8_old_space_firstpage_address\") .starts_with(\"0x\")"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_17.live()
                        }),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        if crate::src::execution::isolate::Isolate::snapshot_available(i_isolate) {
            expected_keys_count = expected_keys_count.wrapping_add(2);
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_18, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_18.p(),
                        c"v8_snapshot_checksum_calculated".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(
                            crash_key_store,
                            t_18.live(),
                        )),
                        expected_result: true,
                    }
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_19, Message);
                        rt::temp!(t_22, basic_string<i8>);
                        rt::temp!(t_21, AssertHelper);
                        Message::ctor(t_19.p());
                        let a_20 = t_19.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_21.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            176,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_22.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8_snapshot_checksum_calculated\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_22.live()
                            }),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_23, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_23.p(),
                        c"v8_snapshot_checksum_expected".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(
                            crash_key_store,
                            t_23.live(),
                        )),
                        expected_result: true,
                    }
                };
                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_27, basic_string<i8>);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            177,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_27.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8_snapshot_checksum_expected\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_27.live()
                            }),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
        }
        if Heap::code_range_base(heap) != 0 {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, basic_string<i8>);
                    CrashKeyStore::ValueForKey(t_28.p(), crash_key_store, {
                        <basic_string<i8>>::ctor_0(
                            t_29.p(),
                            c"v8_code_range_base_address".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_29.live()
                    });
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::starts_with(
                            t_28.live(),
                            c"0x".as_ptr(),
                        )),
                        expected_result: true,
                    }
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_33, basic_string<i8>);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            183,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_33.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.ValueForKey(\"v8_code_range_base_address\") .starts_with(\"0x\")"
                                        .as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_33.live()
                            }),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
        }
        if !PagedSpaceBase::first_page(Heap::code_space(heap) as *mut PagedSpaceBase).is_null() {
            expected_keys_count = expected_keys_count.wrapping_add(1);
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, basic_string<i8>);
                    CrashKeyStore::ValueForKey(t_34.p(), crash_key_store, {
                        <basic_string<i8>>::ctor_0(
                            t_35.p(),
                            c"v8_code_space_firstpage_address".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_35.live()
                    });
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(<basic_string<i8>>::starts_with(
                            t_34.live(),
                            c"0x".as_ptr(),
                        )),
                        expected_result: true,
                    }
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_36, Message);
                        rt::temp!(t_39, basic_string<i8>);
                        rt::temp!(t_38, AssertHelper);
                        Message::ctor(t_36.p());
                        let a_37 = t_36.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            188,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_39.p(), &raw const gtest_are_.assertion_result, c"crash_key_store.ValueForKey(\"v8_code_space_firstpage_address\") .starts_with(\"0x\")".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_39.live()
                            }),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"expected_keys_count".as_ptr(),
                c"crash_key_store.size()".as_ptr(),
                &raw const expected_keys_count,
                &CrashKeyStore::size(crash_key_store),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        // A secondary Isolate must not overwrite the main Isolate's crash keys, and
        // concurrent Scavenge scopes only clear "dump-type" when the last scope
        // exits.
        {
            rt::local!(worker_isolate_wrapper, IsolateWrapper);
            IsolateWrapper::ctor(worker_isolate_wrapper, kNoCounters, false);
            let _worker_isolate_wrapper = rt::guard(worker_isolate_wrapper);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, basic_string<i8>);
                    EqHelper::Compare_string_string(
                        &raw mut gtest_ar,
                        c"main_isolate_address".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8_isolate_address\")".as_ptr(),
                        &raw const main_isolate_address,
                        {
                            CrashKeyStore::ValueForKey(t_43.p(), crash_key_store, {
                                <basic_string<i8>>::ctor_0(
                                    t_44.p(),
                                    c"v8_isolate_address".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_44.live()
                            });
                            t_43.live()
                        },
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_45, Message);
                        rt::temp!(t_47, AssertHelper);
                        Message::ctor(t_45.p());
                        let a_46 = t_45.live() as *const Message;
                        AssertHelper::ctor(
                            t_47.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_47.live(), a_46);
                    }
                }
            }
            {
                rt::local!(main_scavenge, ScopedFullHeapCrashKey);
                ScopedFullHeapCrashKey::ctor(main_scavenge);
                let _main_scavenge = rt::guard(main_scavenge);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_49, basic_string<i8>);
                        rt::temp!(t_48, basic_string<i8>);
                        EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                            &raw mut gtest_ar,
                            c"\"heap\"".as_ptr(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                            c"heap".as_ptr() as *const [i8; 5],
                            {
                                CrashKeyStore::ValueForKey(t_48.p(), crash_key_store, {
                                    <basic_string<i8>>::ctor_0(
                                        t_49.p(),
                                        c"dump-type".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_49.live()
                                });
                                t_48.live()
                            },
                        );
                    }
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_50, Message);
                            rt::temp!(t_52, AssertHelper);
                            Message::ctor(t_50.p());
                            let a_51 = t_50.live() as *const Message;
                            AssertHelper::ctor(
                                t_52.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                202,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_52.live(), a_51);
                        }
                    }
                }
                {
                    rt::local!(worker_scavenge, ScopedFullHeapCrashKey);
                    ScopedFullHeapCrashKey::ctor(worker_scavenge);
                    let _worker_scavenge = rt::guard(worker_scavenge);
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::temp!(t_54, basic_string<i8>);
                            rt::temp!(t_53, basic_string<i8>);
                            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                                &raw mut gtest_ar,
                                c"\"heap\"".as_ptr(),
                                c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                                c"heap".as_ptr() as *const [i8; 5],
                                {
                                    CrashKeyStore::ValueForKey(t_53.p(), crash_key_store, {
                                        <basic_string<i8>>::ctor_0(
                                            t_54.p(),
                                            c"dump-type".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_54.live()
                                    });
                                    t_53.live()
                                },
                            );
                        }
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_55, Message);
                                rt::temp!(t_57, AssertHelper);
                                Message::ctor(t_55.p());
                                let a_56 = t_55.live() as *const Message;
                                AssertHelper::ctor(
                                    t_57.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                    205,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_57.live(), a_56);
                            }
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    {
                        rt::temp!(t_59, basic_string<i8>);
                        rt::temp!(t_58, basic_string<i8>);
                        EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<5>(
                            &raw mut gtest_ar,
                            c"\"heap\"".as_ptr(),
                            c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                            c"heap".as_ptr() as *const [i8; 5],
                            {
                                CrashKeyStore::ValueForKey(t_58.p(), crash_key_store, {
                                    <basic_string<i8>>::ctor_0(
                                        t_59.p(),
                                        c"dump-type".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_59.live()
                                });
                                t_58.live()
                            },
                        );
                    }
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_60, Message);
                            rt::temp!(t_62, AssertHelper);
                            Message::ctor(t_60.p());
                            let a_61 = t_60.live() as *const Message;
                            AssertHelper::ctor(
                                t_62.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                207,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_62.live(), a_61);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, basic_string<i8>);
                    EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<1>(
                        &raw mut gtest_ar,
                        c"\"\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"dump-type\")".as_ptr(),
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                        {
                            CrashKeyStore::ValueForKey(t_63.p(), crash_key_store, {
                                <basic_string<i8>>::ctor_0(t_64.p(), c"dump-type".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_64.live()
                            });
                            t_63.live()
                        },
                    );
                }
                let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_65, Message);
                        rt::temp!(t_67, AssertHelper);
                        Message::ctor(t_65.p());
                        let a_66 = t_65.live() as *const Message;
                        AssertHelper::ctor(
                            t_67.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_67.live(), a_66);
                    }
                }
            }
        }
        // Deprecated per-Isolate callback is ignored (no-op).
        multimap_CrashKeyId_string::__Cr_clear_a7d5e(crash_keys.p());
        Isolate::SetAddCrashKeyCallback(IsolateWrapper::isolate(isolate_wrapper), Some(CrashKeyCallback));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(multimap_CrashKeyId_string::empty(crash_keys.p())),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_71, basic_string<i8>);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_71.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_keys.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_71.live()
                        }),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const TestWithPlatform_IsolateCrashKeys_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestWithPlatform_IsolateCrashKeys_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestWithPlatform_IsolateCrashKeys_Test_test_info_() {
    *TestWithPlatform_IsolateCrashKeys_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_307d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TestWithPlatform".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsolateCrashKeys".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        160,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithPlatform(),
                SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    160,
                ),
                SuiteApiResolver::<WithDefaultPlatformMixin<Test>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                    160,
                ),
                unique_ptr_307d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestWithPlatform_IsolateCrashKeys_Test>>(
                        TestFactoryImpl::<TestWithPlatform_IsolateCrashKeys_Test>::internal_new_9c8f2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TestWithPlatform_IsolateCrashKeys_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMinimal_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMinimal_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test),
    pub delete: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test),
    pub Setup: unsafe fn(*mut IsolateTest_DebugTraceMinimal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_DebugTraceMinimal_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_DebugTraceMinimal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_DebugTraceMinimal_Test_vtable {
        destroy: IsolateTest_DebugTraceMinimal_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_DebugTraceMinimal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_DebugTraceMinimal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_DebugTraceMinimal_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_DebugTraceMinimal_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(crash_key_store, CrashKeyStore);
        CrashKeyStore::ctor(crash_key_store);
        let _crash_key_store = rt::guard(crash_key_store);
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let print_stack = FunctionTemplate::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            IsolateTest_DebugTraceMinimal_Test_TestBody_Lambda::to_fn(
                &IsolateTest_DebugTraceMinimal_Test_TestBody_Lambda { _empty: 0 },
            ),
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
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"printStack".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
                &mut FunctionTemplate::GetFunction(
                    Local::<FunctionTemplate>::op_arrow(&raw const print_stack),
                    context,
                ),
            )),
        )
        .Check();
        let script_src: *const i8 = c"function f3() { return printStack(); }\nfunction f2() { return f3(); }\nfunction f1() { return f2(); }\nf1();".as_ptr();
        let source = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            script_src,
            new_string_type::kNormal,
            -1,
        ));
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"test.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(context, source, origin));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context));
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(crash_key_store, t_1.live())),
                    expected_result: true,
                }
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let mut output = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_6.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
            CrashKeyStore::ValueForKey(&raw mut output, crash_key_store, t_6.live());
        }
        let _output = rt::guard(&raw mut output);
        let expected_output: *const i8 = c"f3 in test.js\nf2 in =\nf1 in =\n<none> in =\n$\n".as_ptr();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_const_i8_ptr(
                &raw mut gtest_ar,
                c"output".as_ptr(),
                c"expected_output".as_ptr(),
                &raw const output,
                &raw const expected_output,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        260,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static IsolateTest_DebugTraceMinimal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsolateTest_DebugTraceMinimal_Test_test_info_() {
    *IsolateTest_DebugTraceMinimal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d476);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DebugTraceMinimal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    220,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                220,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                220,
            ),
            unique_ptr_d476::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_DebugTraceMinimal_Test>>(TestFactoryImpl::<
                    IsolateTest_DebugTraceMinimal_Test,
                >::internal_new_1906f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_DebugTraceMinimal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMinimal_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl IsolateTest_DebugTraceMinimal_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let i_isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut crate::src::execution::isolate::Isolate;
        crate::src::execution::isolate::Isolate::ReportStackAsCrashKey(i_isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMaxLength_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMaxLength_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test),
    pub delete: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test),
    pub Setup: unsafe fn(*mut IsolateTest_DebugTraceMaxLength_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_DebugTraceMaxLength_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_DebugTraceMaxLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_DebugTraceMaxLength_Test_vtable {
        destroy: IsolateTest_DebugTraceMaxLength_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_DebugTraceMaxLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_DebugTraceMaxLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_DebugTraceMaxLength_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_DebugTraceMaxLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(crash_key_store, CrashKeyStore);
        CrashKeyStore::ctor(crash_key_store);
        let _crash_key_store = rt::guard(crash_key_store);
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let print_stack = FunctionTemplate::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            IsolateTest_DebugTraceMaxLength_Test_TestBody_Lambda::to_fn(
                &IsolateTest_DebugTraceMaxLength_Test_TestBody_Lambda { _empty: 0 },
            ),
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
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"printStack".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            Local::<Value>::new_T_373::<Function>(MaybeLocal::<Function>::ToLocalChecked(
                &mut FunctionTemplate::GetFunction(
                    Local::<FunctionTemplate>::op_arrow(&raw const print_stack),
                    context,
                ),
            )),
        )
        .Check();
        // Build a deep stack with long function names to exceed the 1024-byte cap.
        rt::local!(script_src, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            script_src,
            c"function leaf() { return printStack(); }\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _script_src = rt::guard(script_src);
        let frame_count: i32 = 40;
        rt::local!(callee, basic_string<i8>);
        <basic_string<i8>>::ctor_0(callee, c"leaf".as_ptr(), rt::zeroed!(allocator<i8>));
        let _callee = rt::guard(callee);
        for i in 0..frame_count {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"fn_".as_ptr(), {
                    to_string_i32(t_2.p(), i);
                    t_2.live()
                });
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(&raw mut name, t_1.live(), {
                    <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                        t_3.p(),
                        60,
                        b'a' as i8,
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            {
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_5.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_6.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_7.p(),
                                            c"function ".as_ptr(),
                                            &raw const name,
                                        );
                                        t_7.live()
                                    },
                                    c"() { return ".as_ptr(),
                                );
                                t_6.live()
                            },
                            callee,
                        );
                        t_5.live()
                    },
                    c"(); }\n".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(script_src, t_4.live());
            }
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(callee, &raw const name);
        }
        {
            rt::temp!(t_8, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_8.p(), callee, c"();".as_ptr());
            <basic_string<i8>>::op_add_assign_string_ref(script_src, t_8.live());
        }
        let source = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            <basic_string<i8>>::__Cr_c_str_const_e0295(script_src),
            new_string_type::kNormal,
            -1,
        ));
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                c"test.js".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(context, source, origin));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context));
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_9, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_9.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(crash_key_store, t_9.live())),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_13.p(),
                                &raw const gtest_are_.assertion_result,
                                c"crash_key_store.HasKey(\"v8-oom-stack\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_13.live()
                        }),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let mut output = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_14, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_14.p(), c"v8-oom-stack".as_ptr(), rt::zeroed!(allocator<i8>));
            CrashKeyStore::ValueForKey(&raw mut output, crash_key_store, t_14.live());
        }
        let _output = rt::guard(&raw mut output);
        // The reported stack trace is only cut off between frames but not in the
        // middle, so we should exceed the 1024 bytes. However, limit this to at most
        // 100 bytes (60 bytes function name + some space for file name/etc.).
        // The full stack trace has over 3000 characters.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"kMaxLength".as_ptr(),
                c"output.size()".as_ptr(),
                IsolateTest_DebugTraceMaxLength_Test_TestBody_kMaxLength_.p(),
                &<basic_string<i8>>::__Cr_size_const_a6eef(&raw const output),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_usize_usize(
                &raw mut gtest_ar,
                c"output.size()".as_ptr(),
                c"kMaxLength + 100u".as_ptr(),
                &<basic_string<i8>>::__Cr_size_const_a6eef(&raw const output),
                &(1024 + 100),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static IsolateTest_DebugTraceMaxLength_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsolateTest_DebugTraceMaxLength_Test_test_info_() {
    *IsolateTest_DebugTraceMaxLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d161);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DebugTraceMaxLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    263,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                263,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                263,
            ),
            unique_ptr_d161::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<IsolateTest_DebugTraceMaxLength_Test>>(TestFactoryImpl::<
                        IsolateTest_DebugTraceMaxLength_Test,
                    >::internal_new_152e4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_DebugTraceMaxLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DebugTraceMaxLength_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl IsolateTest_DebugTraceMaxLength_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        let i_isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut crate::src::execution::isolate::Isolate;
        crate::src::execution::isolate::Isolate::ReportStackAsCrashKey(i_isolate);
    }
}

/// The reported stack trace is only cut off between frames but not in the
/// middle, so we should exceed the 1024 bytes. However, limit this to at most
/// 100 bytes (60 bytes function name + some space for file name/etc.).
/// The full stack trace has over 3000 characters.
pub const IsolateTest_DebugTraceMaxLength_Test_TestBody_kMaxLength: usize = 1024;

pub static IsolateTest_DebugTraceMaxLength_Test_TestBody_kMaxLength_: rt::Const<usize> =
    rt::Const::new(IsolateTest_DebugTraceMaxLength_Test_TestBody_kMaxLength);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCrashKeyThread {
    pub base: Thread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkerCrashKeyThread_vtable {
    pub destroy: unsafe fn(*mut WorkerCrashKeyThread),
    pub delete: unsafe fn(*mut WorkerCrashKeyThread),
    pub Run: unsafe fn(*mut WorkerCrashKeyThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut WorkerCrashKeyThread),
    pub Dispatch: unsafe fn(*mut WorkerCrashKeyThread),
}

impl rt::Destroy for WorkerCrashKeyThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut WorkerCrashKeyThread) { WorkerCrashKeyThread::dtor(this) }
}

pub static WorkerCrashKeyThread_VTABLE: rt::Const<(rt::VTable<WorkerCrashKeyThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkerCrashKeyThread_vtable {
            destroy: WorkerCrashKeyThread::dtor,
            delete: |p0| unsafe {
                WorkerCrashKeyThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: WorkerCrashKeyThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl WorkerCrashKeyThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"WorkerCrashKeyThread".as_ptr(), 0));
        (*this).base.vptr = &raw const WorkerCrashKeyThread_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _allocator = rt::guard(&raw mut allocator);
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = allocator.get();
        let worker_isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(worker_isolate));
            let _handle_scope = rt::scoped(HandleScope::new(worker_isolate));
            let context = Context::New(
                worker_isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            let i_worker_isolate = worker_isolate as *mut crate::src::execution::isolate::Isolate;
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(V8::HasCrashKeyCallbacks()),
                    expected_result: true,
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
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            331,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"internal::V8::HasCrashKeyCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(i_worker_isolate),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            332,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_worker_isolate->HasCrashKeyStringCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            let key = crate::src::execution::isolate::Isolate::AllocateCrashKeyString(
                i_worker_isolate,
                c"v8-worker-crash-key".as_ptr(),
                crash_key_size::Size64,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_mutrtcvoid_void_ptr(
                    &raw mut gtest_ar,
                    c"nullptr".as_ptr(),
                    c"key".as_ptr(),
                    &std::ptr::null_mut::<rt::c_void>(),
                    &raw const key,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            335,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            crate::src::execution::isolate::Isolate::SetCrashKeyString(
                i_worker_isolate,
                key,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"first-value".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
            );
            crate::src::execution::isolate::Isolate::SetCrashKeyString(
                i_worker_isolate,
                key,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"updated-from-worker".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
            );
            V8::AddCrashKey(
                c"v8-direct-crash-key".as_ptr(),
                crash_key_size::Size32,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"direct-value".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
            );
        }
        Isolate::Dispose(worker_isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_CrashKeyCallbacksWorkerThread_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_CrashKeyCallbacksWorkerThread_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test),
    pub delete: unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test),
    pub Setup:
        unsafe fn(*mut IsolateTest_CrashKeyCallbacksWorkerThread_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_CrashKeyCallbacksWorkerThread_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_CrashKeyCallbacksWorkerThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_CrashKeyCallbacksWorkerThread_Test_vtable {
        destroy: IsolateTest_CrashKeyCallbacksWorkerThread_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_CrashKeyCallbacksWorkerThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_CrashKeyCallbacksWorkerThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_CrashKeyCallbacksWorkerThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_CrashKeyCallbacksWorkerThread_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(crash_key_store, CrashKeyStore);
            CrashKeyStore::ctor(crash_key_store);
            let _crash_key_store = rt::guard(crash_key_store);
            rt::local!(worker_thread, WorkerCrashKeyThread);
            WorkerCrashKeyThread::ctor(worker_thread);
            let _worker_thread = rt::guard(worker_thread);
            LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_736b4(
                crate::src::execution::isolate::Isolate::main_thread_local_heap(TestWithIsolate::i_isolate(
                    this as *const TestWithIsolate,
                )),
                IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda { worker_thread },
            );
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_1.p(), c"v8-worker-crash-key".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(
                            crash_key_store,
                            t_1.live(),
                        )),
                        expected_result: true,
                    }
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
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            356,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_5.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8-worker-crash-key\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_5.live()
                            }),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<20>(
                        &raw mut gtest_ar,
                        c"\"updated-from-worker\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-worker-crash-key\")".as_ptr(),
                        c"updated-from-worker".as_ptr() as *const [i8; 20],
                        {
                            CrashKeyStore::ValueForKey(t_6.p(), crash_key_store, {
                                <basic_string<i8>>::ctor_0(
                                    t_7.p(),
                                    c"v8-worker-crash-key".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_7.live()
                            });
                            t_6.live()
                        },
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_: AssertionResultExpectation = {
                    rt::temp!(t_11, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_11.p(), c"v8-direct-crash-key".as_ptr(), rt::zeroed!(allocator<i8>));
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(CrashKeyStore::HasKey(
                            crash_key_store,
                            t_11.live(),
                        )),
                        expected_result: true,
                    }
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, basic_string<i8>);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            359,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"crash_key_store.HasKey(\"v8-direct-crash-key\")".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, basic_string<i8>);
                    EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                        &raw mut gtest_ar,
                        c"\"direct-value\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-direct-crash-key\")".as_ptr(),
                        c"direct-value".as_ptr() as *const [i8; 13],
                        {
                            CrashKeyStore::ValueForKey(t_16.p(), crash_key_store, {
                                <basic_string<i8>>::ctor_0(
                                    t_17.p(),
                                    c"v8-direct-crash-key".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_17.live()
                            });
                            t_16.live()
                        },
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            361,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(V8::HasCrashKeyCallbacks()),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        363,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(TestWithIsolate::i_isolate(
                        this as *const TestWithIsolate,
                    )),
                ),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        364,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static IsolateTest_CrashKeyCallbacksWorkerThread_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsolateTest_CrashKeyCallbacksWorkerThread_Test_test_info_() {
    *IsolateTest_CrashKeyCallbacksWorkerThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e76);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CrashKeyCallbacksWorkerThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_2e76::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_CrashKeyCallbacksWorkerThread_Test>>(
                    TestFactoryImpl::<IsolateTest_CrashKeyCallbacksWorkerThread_Test>::internal_new_8781a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_CrashKeyCallbacksWorkerThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda {
    pub worker_thread: *mut WorkerCrashKeyThread,
}

impl IsolateTest_CrashKeyCallbacksWorkerThread_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::check!(Thread::Start((*this).worker_thread as *mut Thread), V8_Fatal, c"worker_thread.Start()");
        Thread::Join((*this).worker_thread as *mut Thread);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test),
    pub delete: unsafe fn(*mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test),
    pub Setup: unsafe fn(
        *mut IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_vtable {
        destroy: IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut dummy_key: i32 = 0;
        rt::local!(last_value, basic_string<i8>);
        <basic_string<i8>>::ctor(last_value);
        let _last_value = rt::guard(last_value);
        {
            rt::temp!(t_1, __Cr_function_fn_ab8d8);
            rt::temp!(t_2, __Cr_function_fn_52fc4);
            Isolate::SetCrashKeyStringCallbacks(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                {
                    __Cr_function_fn_ab8d8::__Cr_ctor_Lambda_void_Lambda_647_0f261(
                        t_1.p(),
                        IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373 {
                            dummy_key: &raw mut dummy_key,
                        },
                    );
                    t_1.live()
                },
                {
                    __Cr_function_fn_52fc4::__Cr_ctor_Lambda_void_Lambda_647_c85c3(
                        t_2.p(),
                        IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378 {
                            dummy_key: &raw mut dummy_key,
                            last_value,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(V8::HasCrashKeyCallbacks()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        384,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(TestWithIsolate::i_isolate(
                        this as *const TestWithIsolate,
                    )),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        385,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        crate::src::execution::isolate::Isolate::AddCrashKeyString(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            c"v8-deprecated-key".as_ptr(),
            crash_key_size::Size32,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"from-isolate".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                &raw mut gtest_ar,
                c"\"from-isolate\"".as_ptr(),
                c"last_value".as_ptr(),
                c"from-isolate".as_ptr() as *const [i8; 13],
                last_value,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            rt::local!(crash_key_store, CrashKeyStore);
            CrashKeyStore::ctor(crash_key_store);
            let _crash_key_store = rt::guard(crash_key_store);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(V8::HasCrashKeyCallbacks()),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, basic_string<i8>);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            392,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_17.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i::V8::HasCrashKeyCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        ),
                    ),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                                __size_: 44,
                                _of: std::marker::PhantomData,
                            },
                            393,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
            crate::src::execution::isolate::Isolate::AddCrashKeyString(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"v8-deprecated-key".as_ptr(),
                crash_key_size::Size32,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"from-process-wide".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, basic_string<i8>);
                    EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<18>(
                        &raw mut gtest_ar,
                        c"\"from-process-wide\"".as_ptr(),
                        c"crash_key_store.ValueForKey(\"v8-deprecated-key\")".as_ptr(),
                        c"from-process-wide".as_ptr() as *const [i8; 18],
                        {
                            CrashKeyStore::ValueForKey(t_22.p(), crash_key_store, {
                                <basic_string<i8>>::ctor_0(
                                    t_23.p(),
                                    c"v8-deprecated-key".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_23.live()
                            });
                            t_22.live()
                        },
                    );
                }
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_24, Message);
                        rt::temp!(t_26, AssertHelper);
                        Message::ctor(t_24.p());
                        let a_25 = t_24.live() as *const Message;
                        AssertHelper::ctor(
                            t_26.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            397,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_26.live(), a_25);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<13>(
                    &raw mut gtest_ar,
                    c"\"from-isolate\"".as_ptr(),
                    c"last_value".as_ptr(),
                    c"from-isolate".as_ptr() as *const [i8; 13],
                    last_value,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            398,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
        }
        Isolate::SetCrashKeyStringCallbacks(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            &mut rt::scoped(__Cr_function_fn_ab8d8::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0,
            &mut rt::scoped(__Cr_function_fn_52fc4::__Cr_new_mutrtcvoid_5aa23(std::ptr::null_mut::<rt::c_void>())).0,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    crate::src::execution::isolate::Isolate::HasCrashKeyStringCallbacks(TestWithIsolate::i_isolate(
                        this as *const TestWithIsolate,
                    )),
                ),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_33, basic_string<i8>);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            __size_: 44,
                            _of: std::marker::PhantomData,
                        },
                        404,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_33.p(),
                                &raw const gtest_are_.assertion_result,
                                c"i_isolate()->HasCrashKeyStringCallbacks()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_33.live()
                        }),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
    }
}

pub static IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_test_info_() {
    *IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d5fe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeprecatedIsolateCrashKeyStringCallbacks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    367,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                367,
            ),
            unique_ptr_d5fe::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test>,
                >(TestFactoryImpl::<
                    IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test,
                >::internal_new_4ec4f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373 {
    pub dummy_key: *mut i32,
}

impl IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_373 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperSTREQ(
                &raw mut gtest_ar,
                c"\"v8-deprecated-key\"".as_ptr(),
                c"key".as_ptr(),
                c"v8-deprecated-key".as_ptr(),
                key,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"CrashKeySize::Size32".as_ptr(),
                c"size".as_ptr(),
                &crash_key_size::Size32,
                &raw const size,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        (*this).dummy_key as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378 {
    pub dummy_key: *mut i32,
    pub last_value: *mut basic_string<i8>,
}

impl IsolateTest_DeprecatedIsolateCrashKeyStringCallbacks_Test_TestBody_Lambda_378 {
    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"&dummy_key".as_ptr(),
                c"key".as_ptr(),
                &{ (*this).dummy_key },
                &raw const key,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b((*this).last_value, {
                <basic_string<i8>>::ctor_string_view_0(t_4.p(), value, rt::zeroed!(allocator<i8>));
                t_4.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_IntentionalOomArrayFillCrashKey_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_IntentionalOomArrayFillCrashKey_Test_vtable {
    pub destroy: unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test),
    pub delete: unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test),
    pub SetUp: unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test),
    pub TearDown: unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test),
    pub TestBody: unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test),
    pub Setup:
        unsafe fn(*mut IsolateTest_IntentionalOomArrayFillCrashKey_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IsolateTest_IntentionalOomArrayFillCrashKey_Test_VTABLE: rt::Const<(
    rt::VTable<IsolateTest_IntentionalOomArrayFillCrashKey_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateTest_IntentionalOomArrayFillCrashKey_Test_vtable {
        destroy: IsolateTest_IntentionalOomArrayFillCrashKey_Test::dtor,
        delete: |p0| unsafe {
            IsolateTest_IntentionalOomArrayFillCrashKey_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: IsolateTest_IntentionalOomArrayFillCrashKey_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl IsolateTest_IntentionalOomArrayFillCrashKey_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const IsolateTest_IntentionalOomArrayFillCrashKey_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        crate::include::v8_initialization::V8::SetCrashKeyCallbacks(
            IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_412::to_fn(
                &IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_412 { _empty: 0 },
            ),
            IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_418::to_fn(
                &IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_418 { _empty: 0 },
            ),
        );
        let _handle_scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(this as *const TestWithIsolate)));
        let context = Context::New(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let source_str: *const i8 = c"const a = new Array(2 ** 32 - 1);\nObject.defineProperty(a, 0, { writable: false });\nfor (let i = 0; i < 2; ++i) {\n  try {\n    a.fill(0);\n  } catch (e) {\n    if (!(e instanceof TypeError)) throw e;\n  }\n}\n".as_ptr();
        let source = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            source_str,
            new_string_type::kNormal,
            -1,
        ));
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"alloc_count".as_ptr(),
                &1,
                IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_alloc_count.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"set_count".as_ptr(),
                &2,
                IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_set_count.p(),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        444,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        crate::include::v8_initialization::V8::SetCrashKeyCallbacks(None, None);
    }
}

pub static IsolateTest_IntentionalOomArrayFillCrashKey_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IsolateTest_IntentionalOomArrayFillCrashKey_Test_test_info_() {
    *IsolateTest_IntentionalOomArrayFillCrashKey_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d12);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IsolateTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IntentionalOomArrayFillCrashKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    407,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                407,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                407,
            ),
            unique_ptr_4d12::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IsolateTest_IntentionalOomArrayFillCrashKey_Test>>(
                    TestFactoryImpl::<IsolateTest_IntentionalOomArrayFillCrashKey_Test>::internal_new_6d924(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IsolateTest_IntentionalOomArrayFillCrashKey_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

pub static IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_alloc_count: rt::Global<i32> = rt::Global::new(0);

pub static IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_set_count: rt::Global<i32> = rt::Global::new(0);

pub static IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_dummy_key: rt::Global<i32> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_412 {
    pub _empty: u8,
}

impl IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_412 {
    #[inline]
    pub unsafe fn __invoke(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        Self::call(std::ptr::null::<Self>(), key, size)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8, CrashKeySize) -> *mut rt::c_void> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        if strcmp(key, c"v8-oom-looks-intentional".as_ptr()) != 0 {
            return std::ptr::null_mut::<rt::c_void>();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
                &raw mut gtest_ar,
                c"CrashKeySize::Size32".as_ptr(),
                c"size".as_ptr(),
                &crash_key_size::Size32,
                &raw const size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        414,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_alloc_count.p() =
            (*IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_alloc_count.p()).wrapping_add(1);
        IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_dummy_key.p() as *mut rt::c_void
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_418 {
    pub _empty: u8,
}

impl IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_Lambda_418 {
    #[inline]
    pub unsafe fn __invoke(key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        Self::call(std::ptr::null::<Self>(), key, value);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut rt::c_void, basic_string_view<i8, char_traits_i8>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249::<i32>(
                &raw mut gtest_ar,
                c"&dummy_key".as_ptr(),
                c"key".as_ptr(),
                &IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_dummy_key.p(),
                &raw const key,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        419,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415::<5>(
                &raw mut gtest_ar,
                c"\"true\"".as_ptr(),
                c"value".as_ptr(),
                c"true".as_ptr() as *const [i8; 5],
                &raw const value,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/isolate-unittest.cc".as_ptr(),
                        420,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        *IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_set_count.p() =
            (*IsolateTest_IntentionalOomArrayFillCrashKey_Test_TestBody_set_count.p()).wrapping_add(1);
    }
}
