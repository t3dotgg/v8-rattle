// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc

use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_22d2, unique_ptr_66ad, unique_ptr_e168};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::test_::unittests::copies::include::cppgc::allocation::cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_0b84f, __Cr_source_location___impl_value_0cf3b,
    __Cr_source_location___impl_value_216d3, __Cr_source_location___impl_value_4babb,
    __Cr_source_location___impl_value_5b363, __Cr_source_location___impl_value_74dee,
    __Cr_source_location___impl_value_78198, __Cr_source_location___impl_value_88f86,
    __Cr_source_location___impl_value_92da8, __Cr_source_location___impl_value_9fd93,
    __Cr_source_location___impl_value_c4a6f, __Cr_source_location___impl_value_dbe36,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CrossThreadPersistentTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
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
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub a: i32,
}

impl GCed {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { a: 0 };
        *GCed_destructor_call_count.p() = 0;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *GCed_destructor_call_count.p() = (*GCed_destructor_call_count.p()).wrapping_add(1);
    }
}

pub static GCed_destructor_call_count: rt::Global<usize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner {
    pub base: Thread,
    pub callback_: __Cr_function_fn_d0930,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner_vtable {
    pub destroy: unsafe fn(*mut Runner),
    pub delete: unsafe fn(*mut Runner),
    pub Run: unsafe fn(*mut Runner),
    pub NotifyStartedAndDispatch: unsafe fn(*mut Runner),
    pub Dispatch: unsafe fn(*mut Runner),
}

impl rt::Destroy for Runner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runner) { Runner::dtor(this) }
}

pub static Runner_VTABLE: rt::Const<(rt::VTable<Runner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Runner_vtable {
        destroy: Runner::dtor,
        delete: |p0| unsafe {
            Runner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: Runner::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl Runner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::dtor(&raw mut (*this).callback_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_31_75c08(
        this: *mut Self,
        callback: *mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"CrossThreadPersistent Thread".as_ptr(), 0));
        (*this).base.vptr = &raw const Runner_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda);
            CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda::internal_ctor_Lambda_ref_2b399(t_1.p(), callback);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_311a6(&raw mut (*this).callback_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_31_390b4(
        this: *mut Self,
        callback: *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"CrossThreadPersistent Thread".as_ptr(), 0));
        (*this).base.vptr = &raw const Runner_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda);
            CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda::internal_ctor_Lambda_ref_d7833(t_1.p(), callback);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8d9ac(&raw mut (*this).callback_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn local_ctor_Lambda_Lambda_31_04185(
        this: *mut Self,
        callback: CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"CrossThreadPersistent Thread".as_ptr(), 0));
        (*this).base.vptr = &raw const Runner_VTABLE.0.0.slots as *const rt::Table;
        __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_db7b5(&raw mut (*this).callback_, callback);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { __Cr_function_fn_d0930::call(&raw const (*this).callback_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_vtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTest),
    pub delete: unsafe fn(*mut CrossThreadPersistentTest),
    pub SetUp: unsafe fn(*mut CrossThreadPersistentTest),
    pub TearDown: unsafe fn(*mut CrossThreadPersistentTest),
    pub TestBody: unsafe fn(*mut CrossThreadPersistentTest),
    pub Setup: unsafe fn(*mut CrossThreadPersistentTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CrossThreadPersistentTest_VTABLE: rt::Const<(rt::VTable<CrossThreadPersistentTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CrossThreadPersistentTest_vtable {
            destroy: CrossThreadPersistentTest::dtor,
            delete: |p0| unsafe {
                CrossThreadPersistentTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CrossThreadPersistentTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CrossThreadPersistentTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test {
    pub base: CrossThreadPersistentTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_vtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test),
    pub delete: unsafe fn(*mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test),
    pub SetUp: unsafe fn(*mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test),
    pub TearDown: unsafe fn(*mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test),
    pub TestBody: unsafe fn(*mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test),
    pub Setup: unsafe fn(
        *mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_vtable {
        destroy: CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test::dtor,
        delete: |p0| unsafe {
            CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CrossThreadPersistentTest::ctor(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(holder, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>);
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_1f276(holder, cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9fd93.p() }));
        let _holder = rt::guard(holder);
        {
            rt::local!(runner, Runner);
            {
                rt::temp!(t_1, CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda);
                BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_9b4e_ref_Source_e9311(&raw mut (*t_1.p()).obj, holder, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_78198.p() }));
                Runner::local_ctor_Lambda_Lambda_31_75c08(runner, t_1.live());
            }
            let _runner = rt::guard(runner);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, StrongCrossThreadPersistentPolicy>(
                        holder,
                    ),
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
                                __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            50,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"holder".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    GCed_destructor_call_count.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    GCed_destructor_call_count.p(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            Thread::StartSynchronously(runner as *mut Thread);
            Thread::Join(runner as *mut Thread);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"GCed::destructor_call_count".as_ptr(),
                &0,
                GCed_destructor_call_count.p(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"GCed::destructor_call_count".as_ptr(),
                &1,
                GCed_destructor_call_count.p(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_test_info_() {
    *CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_22d2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainStronglyOnDifferentThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_CrossThreadPersistentTest(),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_22d2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test>,
                >(TestFactoryImpl::<
                    CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test,
                >::internal_new_9cddc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CrossThreadPersistentTest::dtor(this as *mut CrossThreadPersistentTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda {
    pub obj: BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
}

impl rt::Destroy for CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda) {
        CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda::dtor(this)
    }
}

impl CrossThreadPersistentTest_RetainStronglyOnDifferentThread_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_2b399(this: *mut Self, p1: *const Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_9b4e_ref_Source_5e2de(&raw mut (*this).obj, &raw const (*p1).obj, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5b363.p() }));
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_1ae7a(this: *mut Self, p1: *mut Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_9b4e_ref_Source_e9311(&raw mut (*this).obj, &raw mut (*p1).obj, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_74dee.p() }));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_dtor_cf0ff(
            &raw mut (*this).obj,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test {
    pub base: CrossThreadPersistentTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_vtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test),
    pub delete: unsafe fn(*mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test),
    pub SetUp: unsafe fn(*mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test),
    pub TearDown: unsafe fn(*mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test),
    pub TestBody: unsafe fn(*mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test),
    pub Setup: unsafe fn(
        *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_vtable {
        destroy: CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test::dtor,
        delete: |p0| unsafe {
            CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CrossThreadPersistentTest::ctor(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(in_, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>);
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_ef699(in_, cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_4babb.p() }));
        let _in = rt::guard(in_);
        // Set up |out| with an object that is always retained to ensure that the
        // different thread indeed moves back an empty handle.
        rt::local!(out_holder, BasicPersistent<GCed, StrongPersistentPolicy>);
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_e636c(
            out_holder,
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(TestWithHeap::GetAllocationHandle(
                &raw const (*this).base.base,
            )),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c4a6f.p() }),
        );
        let _out_holder = rt::guard(out_holder);
        rt::local!(out, BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>);
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_GCed_ref_SourceLocation_416cb(out, BasicPersistent::<GCed, StrongPersistentPolicy>::op_deref(out_holder), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_216d3.p() }));
        let _out = rt::guard(out);
        {
            rt::local!(temporary_holder, BasicPersistent<GCed, StrongPersistentPolicy>);
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_ctor_GCed_ref_SourceLocation_82996(
                temporary_holder,
                BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::op_deref(in_),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_dbe36.p() }),
            );
            let _temporary_holder = rt::guard(temporary_holder);
            rt::local!(runner, Runner);
            {
                rt::temp!(t_1, CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda);
                let v_2 = t_1.p();
                BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_7daa_ref_Source_67350(&raw mut (*v_2).obj, in_, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0cf3b.p() }));
                (*v_2).out = out;
                Runner::local_ctor_Lambda_Lambda_31_390b4(runner, t_1.live());
            }
            let _runner = rt::guard(runner);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, WeakCrossThreadPersistentPolicy>(
                        in_,
                    ),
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
                                __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            73,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_6.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"in".as_ptr(),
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
                    assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, WeakCrossThreadPersistentPolicy>(
                        out,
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
                                __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc"
                                    .as_ptr(),
                                __size_: 67,
                                _of: std::marker::PhantomData,
                            },
                            74,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_10.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"out".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    GCed_destructor_call_count.p(),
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
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &0,
                    GCed_destructor_call_count.p(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = t_14.live() as *const Message;
                        AssertHelper::ctor(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Clear_c443d(temporary_holder);
            TestWithHeap::PreciseGC(&raw mut (*this).base.base);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"GCed::destructor_call_count".as_ptr(),
                    &1,
                    GCed_destructor_call_count.p(),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_17, Message);
                        rt::temp!(t_19, AssertHelper);
                        Message::ctor(t_17.p());
                        let a_18 = t_17.live() as *const Message;
                        AssertHelper::ctor(
                            t_19.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            80,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_19.live(), a_18);
                    }
                }
            }
            Thread::StartSynchronously(runner as *mut Thread);
            Thread::Join(runner as *mut Thread);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, WeakCrossThreadPersistentPolicy>(
                    out,
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_23, basic_string<i8>);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_23.p(),
                                &raw const gtest_are_.assertion_result,
                                c"out".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_23.live()
                        }),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
    }
}

pub static CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_test_info_() {
    *CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RetainWeaklyOnDifferentThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTypeId_CrossThreadPersistentTest(),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_66ad::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test>,
                >(TestFactoryImpl::<
                    CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test,
                >::internal_new_34222());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CrossThreadPersistentTest::dtor(this as *mut CrossThreadPersistentTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda {
    pub obj: BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
    pub out: *mut BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy>,
}

impl rt::Destroy for CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda) {
        CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda::dtor(this)
    }
}

impl CrossThreadPersistentTest_RetainWeaklyOnDifferentThread_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_d7833(this: *mut Self, p1: *const Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_7daa_ref_Source_eccc5(&raw mut (*this).obj, &raw const (*p1).obj, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_0b84f.p() }));
        (*this).out = (*p1).out;
    }

    #[inline]
    pub unsafe fn internal_ctor_Lambda_ref_a84e0(this: *mut Self, p1: *mut Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_ctor_BasicCrossThreadPersistent_GCed_7daa_ref_Source_67350(&raw mut (*this).obj, &raw mut (*p1).obj, SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_92da8.p() }));
        (*this).out = (*p1).out;
    }

    #[inline]
    pub unsafe fn call(this: *const Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_op_assign_BasicCrossThreadPersistent_GCed_7daa_ref_a1e3e((*this).out, &raw const (*this).obj);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BasicCrossThreadPersistent::<GCed, WeakCrossThreadPersistentPolicy>::internal_dtor_7466d(&raw mut (*this).obj);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_DestroyRacingWithGC_Test {
    pub base: CrossThreadPersistentTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_DestroyRacingWithGC_Test_vtable {
    pub destroy: unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test),
    pub delete: unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test),
    pub SetUp: unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test),
    pub TearDown: unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test),
    pub TestBody: unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test),
    pub Setup:
        unsafe fn(*mut CrossThreadPersistentTest_DestroyRacingWithGC_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CrossThreadPersistentTest_DestroyRacingWithGC_Test_VTABLE: rt::Const<(
    rt::VTable<CrossThreadPersistentTest_DestroyRacingWithGC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CrossThreadPersistentTest_DestroyRacingWithGC_Test_vtable {
        destroy: CrossThreadPersistentTest_DestroyRacingWithGC_Test::dtor,
        delete: |p0| unsafe {
            CrossThreadPersistentTest_DestroyRacingWithGC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CrossThreadPersistentTest_DestroyRacingWithGC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CrossThreadPersistentTest_DestroyRacingWithGC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CrossThreadPersistentTest::ctor(this as *mut CrossThreadPersistentTest);
        *(this as *mut *const rt::Table) =
            &raw const CrossThreadPersistentTest_DestroyRacingWithGC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Destroy a handle on a different thread while at the same time invoking a
        // garbage collection on the original thread.
        rt::local!(holder, BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>);
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_1f276(holder, cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_e5059(TestWithHeap::GetAllocationHandle(&raw const (*this).base.base)), SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_88f86.p() }));
        let _holder = rt::guard(holder);
        rt::local!(runner, Runner);
        Runner::local_ctor_Lambda_Lambda_31_04185(
            runner,
            CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda { obj: holder },
        );
        let _runner = rt::guard(runner);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, StrongCrossThreadPersistentPolicy>(
                    holder,
                ),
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
                            __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"holder".as_ptr(),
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
        Thread::StartSynchronously(runner as *mut Thread);
        TestWithHeap::PreciseGC(&raw mut (*this).base.base);
        Thread::Join(runner as *mut Thread);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::testing_new_T_161_bfa59::<GCed, StrongCrossThreadPersistentPolicy>(
                    holder,
                ),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            __size_: 67,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"holder".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CrossThreadPersistentTest_DestroyRacingWithGC_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CrossThreadPersistentTest_DestroyRacingWithGC_Test_test_info_() {
    *CrossThreadPersistentTest_DestroyRacingWithGC_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e168);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CrossThreadPersistentTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DestroyRacingWithGC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            GetTypeId_CrossThreadPersistentTest(),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<CrossThreadPersistentTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/cross-thread-persistent-unittest.cc".as_ptr(),
                87,
            ),
            unique_ptr_e168::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CrossThreadPersistentTest_DestroyRacingWithGC_Test>>(
                    TestFactoryImpl::<CrossThreadPersistentTest_DestroyRacingWithGC_Test>::internal_new_441a8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CrossThreadPersistentTest_DestroyRacingWithGC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CrossThreadPersistentTest::dtor(this as *mut CrossThreadPersistentTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda {
    pub obj: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
}

impl CrossThreadPersistentTest_DestroyRacingWithGC_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::internal_Clear_7b81d((*this).obj);
    }
}
