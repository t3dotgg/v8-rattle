// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/stack-start-marker-unittest.cc

use crate::include::cppgc::common::StackStartScope;
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions, StackStartMarker};
use crate::include::cppgc::platform::Platform;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_441b_e441b, __Cr_unique_ptr_Heap_f7447, make_unique_T_712, unique_ptr_5205, unique_ptr_639d,
    unique_ptr_9ed9,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGT_const_void_ptr_StackSlot, CmpHelperLT_const_void_ptr_StackSlot,
    CmpHelperLT_const_void_ptr_const_void_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_StackStartMarkerTest;
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::test_::unittests::heap::cppgc::tests::TestWithPlatform;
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
pub struct StackStartMarkerTest {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_vtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest),
    pub delete: unsafe fn(*mut StackStartMarkerTest),
    pub SetUp: unsafe fn(*mut StackStartMarkerTest),
    pub TearDown: unsafe fn(*mut StackStartMarkerTest),
    pub TestBody: unsafe fn(*mut StackStartMarkerTest),
    pub Setup: unsafe fn(*mut StackStartMarkerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackStartMarkerTest_VTABLE: rt::Const<(rt::VTable<StackStartMarkerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StackStartMarkerTest_vtable {
            destroy: StackStartMarkerTest::dtor,
            delete: |p0| unsafe {
                StackStartMarkerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StackStartMarkerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const StackStartMarkerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_StackStartMarkerIsUsed_Test {
    pub base: StackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub delete: unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub SetUp: unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub TearDown: unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub TestBody: unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test),
    pub Setup:
        unsafe fn(*mut StackStartMarkerTest_StackStartMarkerIsUsed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackStartMarkerTest_StackStartMarkerIsUsed_Test_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTest_StackStartMarkerIsUsed_Test_vtable {
        destroy: StackStartMarkerTest_StackStartMarkerIsUsed_Test::dtor,
        delete: |p0| unsafe {
            StackStartMarkerTest_StackStartMarkerIsUsed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackStartMarkerTest_StackStartMarkerIsUsed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackStartMarkerTest_StackStartMarkerIsUsed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StackStartMarkerTest::ctor(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const StackStartMarkerTest_StackStartMarkerIsUsed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let marker = StackStartMarker::new();
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        __Cr_optional_15d95::<StackStartMarker>::__Cr_op_assign_T_444_1bbeb(
            &raw mut options.stack_start_marker,
            marker,
        );
        let mut heap = Heap::Create(
            <shared_ptr<Platform>>::new_TestPlatform_0_418(
                &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base)).0,
            ),
            &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        let internal_heap = crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap.get());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_const_void_ptr(
                &raw mut gtest_ar,
                c"marker.stack_start()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &marker.stack_start(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_const_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"internal_heap->stack()->stack_start()".as_ptr(),
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
                &crate::src::base::platform::platform::Stack::GetStackStart(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static StackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_() {
    *StackStartMarkerTest_StackStartMarkerIsUsed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_441b_e441b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    22,
                );
                t_2.live()
            },
            GetTypeId_StackStartMarkerTest(),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                22,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                22,
            ),
            __Cr_unique_ptr_441b_e441b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackStartMarkerTest_StackStartMarkerIsUsed_Test>>(
                    TestFactoryImpl::<StackStartMarkerTest_StackStartMarkerIsUsed_Test>::internal_new_7df60(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTest_StackStartMarkerIsUsed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackStartMarkerTest::dtor(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    pub base: StackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub delete: unsafe fn(*mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub SetUp: unsafe fn(*mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub TearDown: unsafe fn(*mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub TestBody: unsafe fn(*mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test),
    pub Setup: unsafe fn(
        *mut StackStartMarkerTest_DefaultWithoutStackStartMarker_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_vtable {
        destroy: StackStartMarkerTest_DefaultWithoutStackStartMarker_Test::dtor,
        delete: |p0| unsafe {
            StackStartMarkerTest_DefaultWithoutStackStartMarker_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackStartMarkerTest_DefaultWithoutStackStartMarker_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StackStartMarkerTest::ctor(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut options = Heap_HeapOptions::new();
        let _options = rt::guard(&raw mut options);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    options.stack_start_marker.base.base.base.base.base.__Cr_has_value_const_bef97(),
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
                            __data_: c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"options.stack_start_marker.has_value()".as_ptr(),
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
        let mut heap = Heap::Create(
            <shared_ptr<Platform>>::new_TestPlatform_0_418(
                &mut rt::scoped(TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base)).0,
            ),
            &mut rt::scoped(Heap_HeapOptions::new_HeapOptions_ref(&raw mut options)).0,
        );
        let _heap = rt::guard(&raw mut heap);
        let internal_heap = crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap.get());
        // Without a marker, it should use the default stack start.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_StackSlot_const_void_ptr(
                &raw mut gtest_ar,
                c"v8::base::Stack::GetStackStart()".as_ptr(),
                c"internal_heap->stack()->stack_start()".as_ptr(),
                &crate::src::base::platform::platform::Stack::GetStackStart(),
                &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_() {
    *StackStartMarkerTest_DefaultWithoutStackStartMarker_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_639d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            GetTypeId_StackStartMarkerTest(),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_639d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackStartMarkerTest_DefaultWithoutStackStartMarker_Test>>(
                    TestFactoryImpl::<StackStartMarkerTest_DefaultWithoutStackStartMarker_Test>::internal_new_1a66d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTest_DefaultWithoutStackStartMarker_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackStartMarkerTest::dtor(this as *mut StackStartMarkerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_StackStartScopeIsUsed_Test {
    pub base: StackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_StackStartScopeIsUsed_Test_vtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test),
    pub delete: unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test),
    pub SetUp: unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test),
    pub TearDown: unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test),
    pub TestBody: unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test),
    pub Setup:
        unsafe fn(*mut StackStartMarkerTest_StackStartScopeIsUsed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackStartMarkerTest_StackStartScopeIsUsed_Test_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTest_StackStartScopeIsUsed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTest_StackStartScopeIsUsed_Test_vtable {
        destroy: StackStartMarkerTest_StackStartScopeIsUsed_Test::dtor,
        delete: |p0| unsafe {
            StackStartMarkerTest_StackStartScopeIsUsed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackStartMarkerTest_StackStartScopeIsUsed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackStartMarkerTest_StackStartScopeIsUsed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StackStartMarkerTest::ctor(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const StackStartMarkerTest_StackStartScopeIsUsed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let original_stack_start =
            crate::src::base::platform::platform::Stack::GetStackStart().to_void_ptr() as *const rt::c_void;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_void_ptr_StackSlot(
                &raw mut gtest_ar,
                c"original_stack_start".as_ptr(),
                c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                &raw const original_stack_start,
                &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::local!(scope, StackStartScope);
            StackStartScope::ctor(scope, rt::frame_address());
            let _scope = rt::guard(scope);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGT_const_void_ptr_StackSlot(
                    &raw mut gtest_ar,
                    c"original_stack_start".as_ptr(),
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    &raw const original_stack_start,
                    &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_const_void_ptr_StackSlot(
                    &raw mut gtest_ar,
                    c"original_stack_start".as_ptr(),
                    c"v8::base::Stack::GetStackStart()".as_ptr(),
                    &raw const original_stack_start,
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            let mut heap: __Cr_unique_ptr_Heap_f7447 = {
                rt::temp!(t_11, shared_ptr<TestPlatform>);
                rt::temp!(t_10, Heap_HeapOptions);
                *t_11.p() = TestWithPlatform::GetPlatformHandle(&raw const (*this).base.base);
                Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0_418(t_11.live()), {
                    Heap_HeapOptions::Default_(t_10.p());
                    t_10.live()
                })
            };
            let _heap = rt::guard(&raw mut heap);
            let internal_heap = crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap.get());
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_StackSlot_const_void_ptr(
                    &raw mut gtest_ar,
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    c"internal_heap->stack()->stack_start()".as_ptr(),
                    &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
                    &Stack::stack_start(HeapBase::stack(internal_heap as *mut HeapBase)),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(HeapBase::ShouldCheckForTLSOnStack(
                        internal_heap as *const HeapBase,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                                __size_: 62,
                                _of: std::marker::PhantomData,
                            },
                            60,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"internal_heap->ShouldCheckForTLSOnStack()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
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
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }
}

pub static StackStartMarkerTest_StackStartScopeIsUsed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackStartMarkerTest_StackStartScopeIsUsed_Test_test_info_() {
    *StackStartMarkerTest_StackStartScopeIsUsed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5205);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackStartScopeIsUsed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            GetTypeId_StackStartMarkerTest(),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                47,
            ),
            unique_ptr_5205::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackStartMarkerTest_StackStartScopeIsUsed_Test>>(
                    TestFactoryImpl::<StackStartMarkerTest_StackStartScopeIsUsed_Test>::internal_new_8d0ba(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTest_StackStartScopeIsUsed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackStartMarkerTest::dtor(this as *mut StackStartMarkerTest); }
}

#[inline(never)]
pub unsafe fn TestNestedStackStartScope(outer_stack_start: *const rt::c_void) {
    rt::local!(inner_scope, StackStartScope);
    StackStartScope::ctor(inner_scope, rt::frame_address());
    let _inner_scope = rt::guard(inner_scope);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperGT_const_void_ptr_StackSlot(
            &raw mut gtest_ar,
            c"outer_stack_start".as_ptr(),
            c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
            &raw const outer_stack_start,
            &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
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
                    c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                    67,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_NestedStackStartScopes_Test {
    pub base: StackStartMarkerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackStartMarkerTest_NestedStackStartScopes_Test_vtable {
    pub destroy: unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test),
    pub delete: unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test),
    pub SetUp: unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test),
    pub TearDown: unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test),
    pub TestBody: unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test),
    pub Setup:
        unsafe fn(*mut StackStartMarkerTest_NestedStackStartScopes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StackStartMarkerTest_NestedStackStartScopes_Test_VTABLE: rt::Const<(
    rt::VTable<StackStartMarkerTest_NestedStackStartScopes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StackStartMarkerTest_NestedStackStartScopes_Test_vtable {
        destroy: StackStartMarkerTest_NestedStackStartScopes_Test::dtor,
        delete: |p0| unsafe {
            StackStartMarkerTest_NestedStackStartScopes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StackStartMarkerTest_NestedStackStartScopes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StackStartMarkerTest_NestedStackStartScopes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        StackStartMarkerTest::ctor(this as *mut StackStartMarkerTest);
        *(this as *mut *const rt::Table) =
            &raw const StackStartMarkerTest_NestedStackStartScopes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let original_stack_start =
            crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr() as *const rt::c_void;
        {
            rt::local!(outer_scope, StackStartScope);
            StackStartScope::ctor(outer_scope, rt::frame_address());
            let _outer_scope = rt::guard(outer_scope);
            let outer_stack_start = crate::src::base::platform::platform::Stack::GetEffectiveStackStart().to_void_ptr()
                as *const rt::c_void;
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_const_void_ptr_const_void_ptr(
                    &raw mut gtest_ar,
                    c"outer_stack_start".as_ptr(),
                    c"original_stack_start".as_ptr(),
                    &raw const outer_stack_start,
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            TestNestedStackStartScope(outer_stack_start);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_const_void_ptr_StackSlot(
                    &raw mut gtest_ar,
                    c"outer_stack_start".as_ptr(),
                    c"v8::base::Stack::GetEffectiveStackStart()".as_ptr(),
                    &raw const outer_stack_start,
                    &crate::src::base::platform::platform::Stack::GetEffectiveStackStart(),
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
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            77,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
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
                        c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static StackStartMarkerTest_NestedStackStartScopes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StackStartMarkerTest_NestedStackStartScopes_Test_test_info_() {
    *StackStartMarkerTest_NestedStackStartScopes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9ed9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StackStartMarkerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedStackStartScopes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTypeId_StackStartMarkerTest(),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<StackStartMarkerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/stack-start-marker-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_9ed9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StackStartMarkerTest_NestedStackStartScopes_Test>>(
                    TestFactoryImpl::<StackStartMarkerTest_NestedStackStartScopes_Test>::internal_new_ce573(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StackStartMarkerTest_NestedStackStartScopes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StackStartMarkerTest::dtor(this as *mut StackStartMarkerTest); }
}
