// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-registry-unittest.cc

use crate::include::cppgc::heap::{Heap, Heap_HeapOptions};
use crate::include::cppgc::platform::Platform;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Heap_f7447, __Cr_unique_ptr_dcc9_5dcc9, make_unique_T_712, unique_ptr_43f2, unique_ptr_7bb5,
    unique_ptr_96c9, unique_ptr_bed4, unique_ptr_e78b,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_HeapBase_ptr;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::process_heap::HeapRegistry;
use crate::test_::unittests::copies::include::cppgc::allocation::cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_97f6c;
use crate::test_::unittests::copies::lib::__algorithm::find::find_b676;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_HeapRegistryTest;
use crate::test_::unittests::heap::cppgc::tests::{TestWithPlatform, TestWithPlatform_platform_};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7,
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
pub struct HeapRegistryTest {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest),
    pub delete: unsafe fn(*mut HeapRegistryTest),
    pub SetUp: unsafe fn(*mut HeapRegistryTest),
    pub TearDown: unsafe fn(*mut HeapRegistryTest),
    pub TestBody: unsafe fn(*mut HeapRegistryTest),
    pub Setup: unsafe fn(*mut HeapRegistryTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_VTABLE: rt::Const<(rt::VTable<HeapRegistryTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_vtable {
        destroy: HeapRegistryTest::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const HeapRegistryTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_Empty_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_Empty_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_Empty_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_Empty_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_Empty_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_Empty_Test),
    pub Setup: unsafe fn(*mut HeapRegistryTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<HeapRegistryTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapRegistryTest_Empty_Test_vtable {
            destroy: HeapRegistryTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                HeapRegistryTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HeapRegistryTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapRegistryTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) = &raw const HeapRegistryTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HeapRegistry::GetRegisteredHeapsForTesting().size()".as_ptr(),
                &0,
                &vector_HeapBase_ptr::size(HeapRegistry::GetRegisteredHeapsForTesting()),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HeapRegistryTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_Empty_Test_test_info_() {
    *HeapRegistryTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e78b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_HeapRegistryTest(),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                19,
            ),
            unique_ptr_e78b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_Empty_Test>>(TestFactoryImpl::<
                    HeapRegistryTest_Empty_Test,
                >::internal_new_0c23c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapRegistryTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}

pub unsafe fn Contains(storage: *const vector_HeapBase_ptr, needle: *const Heap) -> bool {
    !__Cr_op_eq_T_T_1f82b::<*mut HeapBase>(
        vector_HeapBase_ptr::end_const(storage),
        find_b676(
            vector_HeapBase_ptr::begin_const(storage),
            vector_HeapBase_ptr::end_const(storage),
            &crate::src::heap::cppgc_internal::heap::Heap::AsBase_const(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_4607c(needle),
            ),
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_RegisterUnregisterHeaps_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_RegisterUnregisterHeaps_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test),
    pub Setup: unsafe fn(*mut HeapRegistryTest_RegisterUnregisterHeaps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_RegisterUnregisterHeaps_Test_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTest_RegisterUnregisterHeaps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_RegisterUnregisterHeaps_Test_vtable {
        destroy: HeapRegistryTest_RegisterUnregisterHeaps_Test::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest_RegisterUnregisterHeaps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapRegistryTest_RegisterUnregisterHeaps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest_RegisterUnregisterHeaps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapRegistryTest_RegisterUnregisterHeaps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let storage = HeapRegistry::GetRegisteredHeapsForTesting();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"storage.size()".as_ptr(),
                &0,
                &vector_HeapBase_ptr::size(storage),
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
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut heap1: __Cr_unique_ptr_Heap_f7447 = {
                rt::temp!(t_4, Heap_HeapOptions);
                Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                    Heap_HeapOptions::Default_(t_4.p());
                    t_4.live()
                })
            };
            let _heap1 = rt::guard(&raw mut heap1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Contains(storage, heap1.get())),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                __size_: 57,
                                _of: std::marker::PhantomData,
                            },
                            38,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Contains(storage, heap1.get())".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"storage.size()".as_ptr(),
                    &1,
                    &vector_HeapBase_ptr::size(storage),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
            {
                let mut heap2: __Cr_unique_ptr_Heap_f7447 = {
                    rt::temp!(t_12, Heap_HeapOptions);
                    Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                        Heap_HeapOptions::Default_(t_12.p());
                        t_12.live()
                    })
                };
                let _heap2 = rt::guard(&raw mut heap2);
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Contains(storage, heap1.get())),
                        expected_result: true,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, basic_string<i8>);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                42,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Contains(storage, heap1.get())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Contains(storage, heap2.get())),
                        expected_result: true,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_20, basic_string<i8>);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                    __size_: 57,
                                    _of: std::marker::PhantomData,
                                },
                                43,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_20.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Contains(storage, heap2.get())".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_20.live()
                                }),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"storage.size()".as_ptr(),
                        &2,
                        &vector_HeapBase_ptr::size(storage),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_21, Message);
                            rt::temp!(t_23, AssertHelper);
                            Message::ctor(t_21.p());
                            let a_22 = t_21.live() as *const Message;
                            AssertHelper::ctor(
                                t_23.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                44,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_23.live(), a_22);
                        }
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Contains(storage, heap1.get())),
                    expected_result: true,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                __size_: 57,
                                _of: std::marker::PhantomData,
                            },
                            46,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_27.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Contains(storage, heap1.get())".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"storage.size()".as_ptr(),
                    &1,
                    &vector_HeapBase_ptr::size(storage),
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_28, Message);
                        rt::temp!(t_30, AssertHelper);
                        Message::ctor(t_28.p());
                        let a_29 = t_28.live() as *const Message;
                        AssertHelper::ctor(
                            t_30.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"storage.size()".as_ptr(),
                &0,
                &vector_HeapBase_ptr::size(storage),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static HeapRegistryTest_RegisterUnregisterHeaps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_RegisterUnregisterHeaps_Test_test_info_() {
    *HeapRegistryTest_RegisterUnregisterHeaps_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_dcc9_5dcc9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterUnregisterHeaps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_HeapRegistryTest(),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                33,
            ),
            __Cr_unique_ptr_dcc9_5dcc9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_RegisterUnregisterHeaps_Test>>(
                    TestFactoryImpl::<HeapRegistryTest_RegisterUnregisterHeaps_Test>::internal_new_7dc18(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapRegistryTest_RegisterUnregisterHeaps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindNullptr_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindNullptr_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test),
    pub Setup: unsafe fn(*mut HeapRegistryTest_DoesNotFindNullptr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_DoesNotFindNullptr_Test_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTest_DoesNotFindNullptr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_DoesNotFindNullptr_Test_vtable {
        destroy: HeapRegistryTest_DoesNotFindNullptr_Test::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest_DoesNotFindNullptr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapRegistryTest_DoesNotFindNullptr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest_DoesNotFindNullptr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapRegistryTest_DoesNotFindNullptr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _heap = rt::scoped({
            rt::temp!(t_1, Heap_HeapOptions);
            Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        });
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(nullptr)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::TryFromManagedPointer(std::ptr::null::<rt::c_void>()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static HeapRegistryTest_DoesNotFindNullptr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_DoesNotFindNullptr_Test_test_info_() {
    *HeapRegistryTest_DoesNotFindNullptr_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_96c9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DoesNotFindNullptr".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        52,
                    );
                    t_2.live()
                },
                GetTypeId_HeapRegistryTest(),
                SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                    52,
                ),
                SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                    52,
                ),
                unique_ptr_96c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_DoesNotFindNullptr_Test>>(
                        TestFactoryImpl::<HeapRegistryTest_DoesNotFindNullptr_Test>::internal_new_d2a15(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapRegistryTest_DoesNotFindNullptr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindStackAddress_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindStackAddress_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test),
    pub Setup: unsafe fn(*mut HeapRegistryTest_DoesNotFindStackAddress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_DoesNotFindStackAddress_Test_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTest_DoesNotFindStackAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_DoesNotFindStackAddress_Test_vtable {
        destroy: HeapRegistryTest_DoesNotFindStackAddress_Test::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest_DoesNotFindStackAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapRegistryTest_DoesNotFindStackAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest_DoesNotFindStackAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapRegistryTest_DoesNotFindStackAddress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut heap: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_1, Heap_HeapOptions);
            Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        };
        let _heap = rt::guard(&raw mut heap);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(&heap)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::TryFromManagedPointer(&raw const heap as *const rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static HeapRegistryTest_DoesNotFindStackAddress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_DoesNotFindStackAddress_Test_test_info_() {
    *HeapRegistryTest_DoesNotFindStackAddress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bed4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoesNotFindStackAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_HeapRegistryTest(),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_bed4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_DoesNotFindStackAddress_Test>>(
                    TestFactoryImpl::<HeapRegistryTest_DoesNotFindStackAddress_Test>::internal_new_5c6df(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapRegistryTest_DoesNotFindStackAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindOffHeap_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_DoesNotFindOffHeap_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test),
    pub Setup: unsafe fn(*mut HeapRegistryTest_DoesNotFindOffHeap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_DoesNotFindOffHeap_Test_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTest_DoesNotFindOffHeap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_DoesNotFindOffHeap_Test_vtable {
        destroy: HeapRegistryTest_DoesNotFindOffHeap_Test::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest_DoesNotFindOffHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapRegistryTest_DoesNotFindOffHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest_DoesNotFindOffHeap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapRegistryTest_DoesNotFindOffHeap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _heap = rt::scoped({
            rt::temp!(t_1, Heap_HeapOptions);
            Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        });
        let mut dummy = make_unique_T_712::<i8>(0);
        let _dummy = rt::guard(&raw mut dummy);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<HeapBase>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(dummy.get())".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                HeapRegistry::TryFromManagedPointer(dummy.get() as *const rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static HeapRegistryTest_DoesNotFindOffHeap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_DoesNotFindOffHeap_Test_test_info_() {
    *HeapRegistryTest_DoesNotFindOffHeap_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7bb5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DoesNotFindOffHeap".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        62,
                    );
                    t_2.live()
                },
                GetTypeId_HeapRegistryTest(),
                SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                    62,
                ),
                SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                    62,
                ),
                unique_ptr_7bb5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_DoesNotFindOffHeap_Test>>(
                        TestFactoryImpl::<HeapRegistryTest_DoesNotFindOffHeap_Test>::internal_new_64cfe(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapRegistryTest_DoesNotFindOffHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test {
    pub base: HeapRegistryTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_vtable {
    pub destroy: unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test),
    pub delete: unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test),
    pub SetUp: unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test),
    pub TearDown: unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test),
    pub TestBody: unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test),
    pub Setup:
        unsafe fn(*mut HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_VTABLE: rt::Const<(
    rt::VTable<HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_vtable {
        destroy: HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test::dtor,
        delete: |p0| unsafe {
            HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        HeapRegistryTest::ctor(this as *mut HeapRegistryTest);
        *(this as *mut *const rt::Table) =
            &raw const HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut heap1: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_1, Heap_HeapOptions);
            Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_1.p());
                t_1.live()
            })
        };
        let _heap1 = rt::guard(&raw mut heap1);
        let mut heap2: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_2, Heap_HeapOptions);
            Heap::Create(<shared_ptr<Platform>>::new_TestPlatform_0(*TestWithPlatform_platform_.p()), {
                Heap_HeapOptions::Default_(t_2.p());
                t_2.live()
            })
        };
        let _heap2 = rt::guard(&raw mut heap2);
        let o =
            cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_97f6c(Heap::GetAllocationHandle(heap1.op_arrow()));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapBase>(
                &raw mut gtest_ar,
                c"&cppgc::internal::Heap::From(heap1.get())->AsBase()".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(o)".as_ptr(),
                &crate::src::heap::cppgc_internal::heap::Heap::AsBase(
                    crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap1.get()),
                ),
                &HeapRegistry::TryFromManagedPointer(o as *const rt::c_void),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7::<HeapBase>(
                &raw mut gtest_ar,
                c"&cppgc::internal::Heap::From(heap2.get())->AsBase()".as_ptr(),
                c"HeapRegistry::TryFromManagedPointer(o)".as_ptr(),
                &crate::src::heap::cppgc_internal::heap::Heap::AsBase(
                    crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(heap2.get()),
                ),
                &HeapRegistry::TryFromManagedPointer(o as *const rt::c_void),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_test_info_() {
    *HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_43f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapRegistryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindsRightHeapForOnHeapAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTypeId_HeapRegistryTest(),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<HeapRegistryTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/heap-registry-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_43f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test>>(
                    TestFactoryImpl::<HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test>::internal_new_a085e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapRegistryTest_FindsRightHeapForOnHeapAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HeapRegistryTest::dtor(this as *mut HeapRegistryTest); }
}
