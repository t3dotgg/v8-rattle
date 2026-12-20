// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/heap-object-header-unittest.cc

use crate::lib::__atomic::atomic_ref::atomic_ref;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0bac, unique_ptr_3b9f, unique_ptr_4448, unique_ptr_4661, unique_ptr_69da,
    unique_ptr_6f6f, unique_ptr_74f3, unique_ptr_7fed, unique_ptr_9c4a, unique_ptr_d384,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::heap::cppgc_internal::globals::{kAllocationGranularity, kAllocationMask};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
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
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Constructor_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Constructor_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_Constructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_Constructor_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_Constructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_Constructor_Test_vtable {
        destroy: HeapObjectHeaderTest_Constructor_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_Constructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_Constructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_Constructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_Constructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const kSize,
                &HeapObjectHeader::AllocatedSize_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_Constructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_Constructor_Test_test_info_() {
    *HeapObjectHeaderTest_Constructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3b9f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_3b9f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_Constructor_Test>>(TestFactoryImpl::<
                        HeapObjectHeaderTest_Constructor_Test,
                    >::internal_new_3e6bd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_Constructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Payload_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Payload_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_Payload_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_Payload_Test_VTABLE: rt::Const<
    (rt::VTable<HeapObjectHeaderTest_Payload_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_Payload_Test_vtable {
        destroy: HeapObjectHeaderTest_Payload_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_Payload_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_Payload_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_Payload_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_Payload_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<ConstAddress>(&header) + sizeof(HeapObjectHeader)".as_ptr(),
                c"header.ObjectStart()".as_ptr(),
                &(header as *const u8).add(size_of::<HeapObjectHeader>()),
                &HeapObjectHeader::ObjectStart(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_Payload_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_Payload_Test_test_info_() {
    *HeapObjectHeaderTest_Payload_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c4a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Payload".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_9c4a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_Payload_Test>>(TestFactoryImpl::<
                    HeapObjectHeaderTest_Payload_Test,
                >::internal_new_29744(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_Payload_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_PayloadEnd_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_PayloadEnd_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_PayloadEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_PayloadEnd_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_PayloadEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_PayloadEnd_Test_vtable {
        destroy: HeapObjectHeaderTest_PayloadEnd_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_PayloadEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_PayloadEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_PayloadEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_PayloadEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_const_u8_ptr_u8_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<ConstAddress>(&header) + kSize".as_ptr(),
                c"header.ObjectEnd()".as_ptr(),
                &(header as *const u8).add(kSize),
                &HeapObjectHeader::ObjectEnd_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_PayloadEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_PayloadEnd_Test_test_info_() {
    *HeapObjectHeaderTest_PayloadEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PayloadEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_6f6f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_PayloadEnd_Test>>(TestFactoryImpl::<
                        HeapObjectHeaderTest_PayloadEnd_Test,
                    >::internal_new_be2e7(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_PayloadEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_GetGCInfoIndex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_GetGCInfoIndex_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_GetGCInfoIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_GetGCInfoIndex_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_GetGCInfoIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_GetGCInfoIndex_Test_vtable {
        destroy: HeapObjectHeaderTest_GetGCInfoIndex_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_GetGCInfoIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_GetGCInfoIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_GetGCInfoIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_GetGCInfoIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex<AccessMode::kAtomic>()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_1(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_GetGCInfoIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_GetGCInfoIndex_Test_test_info_() {
    *HeapObjectHeaderTest_GetGCInfoIndex_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d384);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetGCInfoIndex".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        46,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    46,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    46,
                ),
                unique_ptr_d384::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_GetGCInfoIndex_Test>>(
                        TestFactoryImpl::<HeapObjectHeaderTest_GetGCInfoIndex_Test>::internal_new_8b2d0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapObjectHeaderTest_GetGCInfoIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_AllocatedSize_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_AllocatedSize_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_AllocatedSize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_AllocatedSize_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_AllocatedSize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_AllocatedSize_Test_vtable {
        destroy: HeapObjectHeaderTest_AllocatedSize_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_AllocatedSize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_AllocatedSize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_AllocatedSize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_AllocatedSize_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity * 23;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const kSize,
                &HeapObjectHeader::AllocatedSize_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize<AccessMode::kAtomic>()".as_ptr(),
                &raw const kSize,
                &HeapObjectHeader::AllocatedSize_1(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_AllocatedSize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_AllocatedSize_Test_test_info_() {
    *HeapObjectHeaderTest_AllocatedSize_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_4448);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AllocatedSize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        54,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    54,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    54,
                ),
                unique_ptr_4448::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_AllocatedSize_Test>>(
                        TestFactoryImpl::<HeapObjectHeaderTest_AllocatedSize_Test>::internal_new_b1f57(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapObjectHeaderTest_AllocatedSize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_IsLargeObject_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_IsLargeObject_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_IsLargeObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_IsLargeObject_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_IsLargeObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_IsLargeObject_Test_vtable {
        destroy: HeapObjectHeaderTest_IsLargeObject_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_IsLargeObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_IsLargeObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_IsLargeObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_IsLargeObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity * 23;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"header.IsLargeObject()".as_ptr(),
                &false,
                &HeapObjectHeader::IsLargeObject_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"false".as_ptr(),
                c"header.IsLargeObject<AccessMode::kAtomic>()".as_ptr(),
                &false,
                &HeapObjectHeader::IsLargeObject_1(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        rt::local!(large_header, HeapObjectHeader);
        HeapObjectHeader::ctor(large_header, 0, (17i32 + 1) as u16);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"large_header.IsLargeObject()".as_ptr(),
                &true,
                &HeapObjectHeader::IsLargeObject_0(large_header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true".as_ptr(),
                c"large_header.IsLargeObject<AccessMode::kAtomic>()".as_ptr(),
                &true,
                &HeapObjectHeader::IsLargeObject_1(large_header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_IsLargeObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_IsLargeObject_Test_test_info_() {
    *HeapObjectHeaderTest_IsLargeObject_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7fed);
            <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IsLargeObject".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        62,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    62,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                    62,
                ),
                unique_ptr_7fed::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_IsLargeObject_Test>>(
                        TestFactoryImpl::<HeapObjectHeaderTest_IsLargeObject_Test>::internal_new_26b97(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl HeapObjectHeaderTest_IsLargeObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test),
    pub Setup: unsafe fn(
        *mut HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_vtable {
        destroy: HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
        HeapObjectHeader::MarkAsFullyConstructed(header);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsInConstruction_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsInConstruction()".as_ptr(),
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
        // Size shares the same bitfield and should be unaffected by
        // MarkObjectAsFullyConstructed.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"header.AllocatedSize()".as_ptr(),
                &raw const kSize,
                &HeapObjectHeader::AllocatedSize_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_test_info_() {
    *HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4661);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MarkObjectAsFullyConstructed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                73,
            ),
            unique_ptr_4661::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test>>(
                    TestFactoryImpl::<HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test>::internal_new_f326e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_MarkObjectAsFullyConstructed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_TryMark_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_TryMark_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_TryMark_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_TryMark_Test_VTABLE: rt::Const<
    (rt::VTable<HeapObjectHeaderTest_TryMark_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_TryMark_Test_vtable {
        destroy: HeapObjectHeaderTest_TryMark_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_TryMark_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_TryMark_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_TryMark_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_TryMark_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity * 7;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        90,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // TryMarkAtomic.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(header)),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // GCInfoIndex shares the same bitfield and should be unaffected by
        // TryMarkAtomic.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
    }
}

pub static HeapObjectHeaderTest_TryMark_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_TryMark_Test_test_info_() {
    *HeapObjectHeaderTest_TryMark_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_74f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TryMark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_74f3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_TryMark_Test>>(TestFactoryImpl::<
                    HeapObjectHeaderTest_TryMark_Test,
                >::internal_new_6a47e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_TryMark_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Unmark_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_Unmark_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test),
    pub Setup: unsafe fn(*mut HeapObjectHeaderTest_Unmark_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_Unmark_Test_VTABLE: rt::Const<(rt::VTable<HeapObjectHeaderTest_Unmark_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HeapObjectHeaderTest_Unmark_Test_vtable {
            destroy: HeapObjectHeaderTest_Unmark_Test::dtor,
            delete: |p0| unsafe {
                HeapObjectHeaderTest_Unmark_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: HeapObjectHeaderTest_Unmark_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl HeapObjectHeaderTest_Unmark_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_Unmark_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kGCInfoIndex: u16 = 17;
        let kSize = kAllocationGranularity * 7;
        rt::local!(header, HeapObjectHeader);
        HeapObjectHeader::ctor(header, kSize, kGCInfoIndex);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(header)),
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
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
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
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
        HeapObjectHeader::Unmark_0(header);
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header)),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        rt::local!(header2, HeapObjectHeader);
        HeapObjectHeader::ctor(header2, kSize, kGCInfoIndex);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header2)),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(header2)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_30, basic_string<i8>);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_30.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.TryMarkAtomic()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_30.live()
                        }),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header2)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_34, basic_string<i8>);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_34.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_34.live()
                        }),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        HeapObjectHeader::Unmark_1(header2);
        // GCInfoIndex shares the same bitfield and should be unaffected by Unmark.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u16_u16(
                &raw mut gtest_ar,
                c"kGCInfoIndex".as_ptr(),
                c"header2.GetGCInfoIndex()".as_ptr(),
                &raw const kGCInfoIndex,
                &HeapObjectHeader::GetGCInfoIndex_0(header2),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::IsMarked_0(header2)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            __size_: 62,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header2.IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
    }
}

pub static HeapObjectHeaderTest_Unmark_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_Unmark_Test_test_info_() {
    *HeapObjectHeaderTest_Unmark_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unmark".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_0bac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<HeapObjectHeaderTest_Unmark_Test>>(TestFactoryImpl::<
                    HeapObjectHeaderTest_Unmark_Test,
                >::internal_new_c6959(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_Unmark_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Payload {
    pub value: usize,
}

impl Payload {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 5 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThread {
    pub base: Thread,
    pub header_: *mut HeapObjectHeader,
    pub payload_: *mut Payload,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentGCThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentGCThread),
    pub delete: unsafe fn(*mut ConcurrentGCThread),
    pub Run: unsafe fn(*mut ConcurrentGCThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentGCThread),
    pub Dispatch: unsafe fn(*mut ConcurrentGCThread),
}

impl rt::Destroy for ConcurrentGCThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentGCThread) { ConcurrentGCThread::dtor(this) }
}

pub static ConcurrentGCThread_VTABLE: rt::Const<(rt::VTable<ConcurrentGCThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentGCThread_vtable {
            destroy: ConcurrentGCThread::dtor,
            delete: |p0| unsafe {
                ConcurrentGCThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentGCThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentGCThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, header: *mut HeapObjectHeader, payload: *mut Payload) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"Thread accessing object.".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentGCThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).header_ = header;
        (*this).payload_ = payload;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while HeapObjectHeader::IsInConstruction_1((*this).header_) {}
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<usize>(
            &mut atomic_ref::<usize>::new_usize_ref(&raw mut (*(*this).payload_).value)
                .base
                .__Cr_load_memory_order_const_e820c(memory_order_relaxed),
        )];
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_vtable {
    pub destroy: unsafe fn(*mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test),
    pub delete: unsafe fn(*mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test),
    pub SetUp: unsafe fn(*mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test),
    pub TearDown: unsafe fn(*mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test),
    pub TestBody: unsafe fn(*mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test),
    pub Setup: unsafe fn(
        *mut HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_VTABLE: rt::Const<(
    rt::VTable<HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_vtable {
        destroy: HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test::dtor,
        delete: |p0| unsafe {
            HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Object publishing: Test checks that non-atomic stores in the payload can be
        // guarded using MarkObjectAsFullyConstructed/IsInConstruction. The test
        // relies on TSAN to find data races.
        let kSize: usize = (size_of::<HeapObjectHeader>() + size_of::<Payload>() + kAllocationMask) & !kAllocationMask;
        rt::local!(data, rt::Align8<[i8; 16]>);
        let header = &raw mut (*data).0 as *mut HeapObjectHeader;
        HeapObjectHeader::ctor(header, kSize, 1);
        rt::local!(gc_thread, ConcurrentGCThread);
        ConcurrentGCThread::ctor(gc_thread, header, HeapObjectHeader::ObjectStart(header) as *mut Payload);
        let _gc_thread = rt::guard(gc_thread);
        rt::check!(Thread::Start(gc_thread as *mut Thread), V8_Fatal, c"gc_thread.Start()");
        rt::new_at(HeapObjectHeader::ObjectStart(header) as *mut Payload, Payload::new());
        HeapObjectHeader::MarkAsFullyConstructed(header);
        Thread::Join(gc_thread as *mut Thread);
    }
}

pub static HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_test_info_() {
    *HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"HeapObjectHeaderTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructionBitProtectsNonAtomicWrites".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/heap-object-header-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_69da::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test>,
                >(TestFactoryImpl::<
                    HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test,
                >::internal_new_6c334());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapObjectHeaderTest_ConstructionBitProtectsNonAtomicWrites_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
