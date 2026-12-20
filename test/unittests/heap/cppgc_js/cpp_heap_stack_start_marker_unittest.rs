// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::StackStartMarker;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CppHeap_ec652, make_unique_T_712, unique_ptr_1b85, unique_ptr_371c, unique_ptr_4856,
    unique_ptr_8efd,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::heap::Heap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLT_const_void_ptr_StackSlot, CmpHelperLT_const_void_ptr_const_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_CppHeapStackStartMarkerTest;
use crate::test_::unittests::test_utils::{IsolateWrapper, WithDefaultPlatformMixin, kNoCounters};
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
pub struct CppHeapStackStartMarkerTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_vtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub SetUp: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub TearDown: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub TestBody: unsafe fn(*mut CppHeapStackStartMarkerTest),
    pub Setup: unsafe fn(*mut CppHeapStackStartMarkerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppHeapStackStartMarkerTest_VTABLE: rt::Const<(rt::VTable<CppHeapStackStartMarkerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CppHeapStackStartMarkerTest_vtable {
            destroy: CppHeapStackStartMarkerTest::dtor,
            delete: |p0| unsafe {
                CppHeapStackStartMarkerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CppHeapStackStartMarkerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const CppHeapStackStartMarkerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test {
    pub base: CppHeapStackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub SetUp: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub TearDown: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub TestBody: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub Setup: unsafe fn(
        *mut CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable {
        destroy: CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test::dtor,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppHeapStackStartMarkerTest::ctor(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let marker = StackStartMarker::new();
        let mut params = CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0);
        let _params = rt::guard(&raw mut params);
        __Cr_optional_15d95::<StackStartMarker>::__Cr_op_assign_T_444_1bbeb(&raw mut params.stack_start_marker, marker);
        let mut cpp_heap = CppHeap::Create(
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw const params,
        );
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        let internal_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(cpp_heap.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &Stack::stack_start(crate::src::heap::cppgc_js::cpp_heap::CppHeap::stack(internal_heap)),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack_start_marker()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &(*__Cr_optional_15d95::<StackStartMarker>::__Cr_op_arrow_020a9(&mut HeapBase::stack_start_marker(
                    internal_heap as *mut HeapBase,
                )))
                .stack_start(),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_const_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"internal_heap->stack()->stack_start()".as_ptr(),
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                &Stack::stack_start(crate::src::heap::cppgc_js::cpp_heap::CppHeap::stack(internal_heap)),
                &crate::src::base::platform::platform::Stack::GetStackStart(),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_() {
    *CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8efd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppHeapStackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackStartMarkerIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_CppHeapStackStartMarkerTest(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_8efd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test>>(
                    TestFactoryImpl::<CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test>::internal_new_f9f9c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTest_StackStartMarkerIsUsed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppHeapStackStartMarkerTest::dtor(this as *mut CppHeapStackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    pub base: CppHeapStackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub SetUp: unsafe fn(*mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub TearDown: unsafe fn(*mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub TestBody: unsafe fn(*mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub Setup: unsafe fn(
        *mut CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable {
        destroy: CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test::dtor,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppHeapStackStartMarkerTest::ctor(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut params = CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0);
        let _params = rt::guard(&raw mut params);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    params.stack_start_marker.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc"
                                .as_ptr(),
                            __size_: 74,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"params.stack_start_marker.has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut cpp_heap = CppHeap::Create(
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw const params,
        );
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        let internal_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(cpp_heap.get());
        // Without a marker, it should use the default stack start.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_StackSlot_const_void_ptr(
                &raw mut gtest_ar,
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &crate::src::base::platform::platform::Stack::GetStackStart(),
                &Stack::stack_start(crate::src::heap::cppgc_js::cpp_heap::CppHeap::stack(internal_heap)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    HeapBase::stack_start_marker(internal_heap as *mut HeapBase)
                        .base
                        .base
                        .base
                        .base
                        .base
                        .__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc"
                                .as_ptr(),
                            __size_: 74,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"internal_heap->stack_start_marker().has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_() {
    *CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_371c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppHeapStackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultWithoutStackStartMarker".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            GetTypeId_CppHeapStackStartMarkerTest(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_371c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test>,
                >(TestFactoryImpl::<
                    CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test,
                >::internal_new_b0fdc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppHeapStackStartMarkerTest::dtor(this as *mut CppHeapStackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test {
    pub base: CppHeapStackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_vtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test),
    pub SetUp: unsafe fn(*mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test),
    pub TearDown: unsafe fn(*mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test),
    pub TestBody: unsafe fn(*mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test),
    pub Setup: unsafe fn(
        *mut CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_vtable {
        destroy: CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test::dtor,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppHeapStackStartMarkerTest::ctor(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let marker = StackStartMarker::new();
        let mut params = CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0);
        let _params = rt::guard(&raw mut params);
        __Cr_optional_15d95::<StackStartMarker>::__Cr_op_assign_T_444_1bbeb(&raw mut params.stack_start_marker, marker);
        let mut cpp_heap = CppHeap::Create(
            WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
            &raw const params,
        );
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        let expected_stack_start = marker.stack_start() as *const rt::c_void;
        IsolateWrapper::set_cpp_heap_for_next_isolate(__Cr_unique_ptr_CppHeap_ec652::new(&raw mut cpp_heap));
        rt::local!(isolate_wrapper, IsolateWrapper);
        IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
        let _isolate_wrapper = rt::guard(isolate_wrapper);
        let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"expected_stack_start".as_ptr(),
                c"i_isolate->heap()->stack().stack_start()".as_ptr(),
                &raw const expected_stack_start,
                &Stack::stack_start(Heap::stack(Isolate::heap(i_isolate))),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_test_info_() {
    *CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppHeapStackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsolateUsesStackStartMarker".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            GetTypeId_CppHeapStackStartMarkerTest(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                54,
            ),
            unique_ptr_1b85::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test>,
                >(TestFactoryImpl::<
                    CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test,
                >::internal_new_a6c40());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTest_IsolateUsesStackStartMarker_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppHeapStackStartMarkerTest::dtor(this as *mut CppHeapStackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test {
    pub base: CppHeapStackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_vtable {
    pub destroy: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test),
    pub delete: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test),
    pub SetUp: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test),
    pub TearDown: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test),
    pub TestBody: unsafe fn(*mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test),
    pub Setup: unsafe fn(
        *mut CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_VTABLE: rt::Const<(
    rt::VTable<CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_vtable {
        destroy: CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test::dtor,
        delete: |p0| unsafe {
            CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CppHeapStackStartMarkerTest::ctor(this as *mut CppHeapStackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let original_stack_start =
            crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr() as *const rt::c_void;
        {
            rt::local!(scope, StackStartScope);
            StackStartScope::ctor(scope, rt::frame_address());
            let _scope = rt::guard(scope);
            let scoped_stack_start = crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr()
                as *const rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_const_void_ptr_const_void_ptr(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"original_stack_start".as_ptr(),
                    &raw const scoped_stack_start,
                    &raw const original_stack_start,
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            76,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            let mut params = CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0);
            let _params = rt::guard(&raw mut params);
            let mut cpp_heap = CppHeap::Create(
                WithDefaultPlatformMixin::<Test>::platform(&raw const (*this).base.base),
                &raw const params,
            );
            let _cpp_heap = rt::guard(&raw mut cpp_heap);
            let internal_heap = crate::src::heap::cppgc_js::cpp_heap::CppHeap::From(cpp_heap.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_const_void_ptr_const_void_ptr(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"internal_heap->stack()->stack_start()".as_ptr(),
                    &raw const scoped_stack_start,
                    &Stack::stack_start(crate::src::heap::cppgc_js::cpp_heap::CppHeap::stack(internal_heap)),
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            81,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            IsolateWrapper::set_cpp_heap_for_next_isolate(__Cr_unique_ptr_CppHeap_ec652::new(&raw mut cpp_heap));
            rt::local!(isolate_wrapper, IsolateWrapper);
            IsolateWrapper::ctor(isolate_wrapper, kNoCounters, true);
            let _isolate_wrapper = rt::guard(isolate_wrapper);
            let i_isolate = IsolateWrapper::i_isolate(isolate_wrapper);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_const_void_ptr_const_void_ptr(
                    &raw mut gtest_ar,
                    c"scoped_stack_start".as_ptr(),
                    c"i_isolate->heap()->stack().stack_start()".as_ptr(),
                    &raw const scoped_stack_start,
                    &Stack::stack_start(Heap::stack(Isolate::heap(i_isolate))),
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
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"original_stack_start".as_ptr(),
                c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                &raw const original_stack_start,
                &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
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
                        c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_test_info_() {
    *CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4856);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CppHeapStackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackStartScopeIsUsedByCppHeapAndIsolate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_CppHeapStackStartMarkerTest(),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<CppHeapStackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc-js/cpp-heap-stack-start-marker-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_4856::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test>,
                >(TestFactoryImpl::<
                    CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test,
                >::internal_new_133ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CppHeapStackStartMarkerTest_StackStartScopeIsUsedByCppHeapAndIsolate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CppHeapStackStartMarkerTest::dtor(this as *mut CppHeapStackStartMarkerTest); }
}
