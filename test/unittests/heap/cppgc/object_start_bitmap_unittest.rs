// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-start-bitmap-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0993, unique_ptr_0f33, unique_ptr_2155, unique_ptr_455f, unique_ptr_57aa,
    unique_ptr_8459, unique_ptr_8cf2, unique_ptr_ae45, unique_ptr_bcc2, unique_ptr_e056, unique_ptr_e957,
    unique_ptr_f648, unique_ptr_fd4e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::kPageSize;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ObjectStartBitmapTest;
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
pub struct PageWithBitmap {
    pub allocator_: PageAllocator,
    pub base_: *mut rt::c_void,
    pub bitmap_: *mut ObjectStartBitmap,
}

impl PageWithBitmap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PageAllocator::ctor(&raw mut (*this).allocator_);
        (*this).base_ = PageAllocator::AllocatePages(
            &raw mut (*this).allocator_,
            std::ptr::null_mut::<rt::c_void>(),
            kPageSize,
            kPageSize,
            crate::include::v8_platform::PageAllocator::kReadWrite,
        );
        let p_1 = (*this).base_ as *mut ObjectStartBitmap;
        ObjectStartBitmap::ctor(p_1);
        (*this).bitmap_ = p_1;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PageAllocator::FreePages(&raw mut (*this).allocator_, (*this).base_, kPageSize);
        PageAllocator::dtor(&raw mut (*this).allocator_);
    }

    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *mut ObjectStartBitmap { (*this).bitmap_ }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut rt::c_void { (*this).base_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest {
    pub base: Test,
    pub page: PageWithBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_VTABLE: rt::Const<(rt::VTable<ObjectStartBitmapTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ObjectStartBitmapTest_vtable {
            destroy: ObjectStartBitmapTest::dtor,
            delete: |p0| unsafe {
                ObjectStartBitmapTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ObjectStartBitmapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ObjectStartBitmapTest_VTABLE.0.0.slots as *const rt::Table;
        PageWithBitmap::ctor(&raw mut (*this).page);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ObjectStartBitmapTest_VTABLE.0.0.slots as *const rt::Table;
        PageWithBitmap::dtor(&raw mut (*this).page);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn AllocateObject(this: *mut Self, object_position: usize) {
        ObjectStartBitmap::SetBit::<0>(Self::bitmap(this), Self::ObjectAddress(this, object_position));
    }

    #[inline]
    pub unsafe fn FreeObject(this: *mut Self, object_position: usize) {
        ObjectStartBitmap::ClearBit::<0>(Self::bitmap(this), Self::ObjectAddress(this, object_position));
    }

    #[inline]
    pub unsafe fn CheckObjectAllocated(this: *mut Self, object_position: usize) -> bool {
        ObjectStartBitmap::CheckBit_0(Self::bitmap(this), Self::ObjectAddress(this, object_position))
    }

    #[inline]
    pub unsafe fn ObjectAddress(this: *const Self, pos: usize) -> *mut u8 {
        (PageWithBitmap::base(&raw const (*this).page) as usize)
            .wrapping_add(pos.wrapping_mul(ObjectStartBitmap::Granularity())) as *mut u8
    }

    #[inline]
    pub unsafe fn ObjectHeader(this: *const Self, pos: usize) -> *mut HeapObjectHeader {
        Self::ObjectAddress(this, pos) as *mut HeapObjectHeader
    }

    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *mut ObjectStartBitmap {
        PageWithBitmap::bitmap(&raw const (*this).page)
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        let mut count: usize = 0;
        ObjectStartBitmap::internal_Iterate_Lambda_Lambda_const_219_d80f7(
            Self::bitmap(this),
            ObjectStartBitmapTest_IsEmpty_Lambda { count: &raw mut count },
        );
        count == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_IsEmpty_Lambda {
    pub count: *mut usize,
}

impl ObjectStartBitmapTest_IsEmpty_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut u8) { *(*this).count = (*(*this).count).wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test),
    pub Setup: unsafe fn(
        *mut ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_vtable {
        destroy: ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let max_entries: usize = 16384;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"max_entries".as_ptr(),
                &0,
                &raw const max_entries,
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_test_info_() {
    *ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd4e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreThanZeroEntriesPossible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                82,
            ),
            unique_ptr_fd4e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test>::internal_new_89f78(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_MoreThanZeroEntriesPossible_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_InitialEmpty_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_InitialEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest_InitialEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_InitialEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_InitialEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_InitialEmpty_Test_vtable {
        destroy: ObjectStartBitmapTest_InitialEmpty_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_InitialEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_InitialEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_InitialEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_InitialEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::IsEmpty(
                    this as *const ObjectStartBitmapTest,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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

pub static ObjectStartBitmapTest_InitialEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_InitialEmpty_Test_test_info_() {
    *ObjectStartBitmapTest_InitialEmpty_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8cf2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InitialEmpty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        87,
                    );
                    t_2.live()
                },
                GetTypeId_ObjectStartBitmapTest(),
                SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                    87,
                ),
                SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                    87,
                ),
                unique_ptr_8cf2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_InitialEmpty_Test>>(
                        TestFactoryImpl::<ObjectStartBitmapTest_InitialEmpty_Test>::internal_new_7690d(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectStartBitmapTest_InitialEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test),
    pub Setup:
        unsafe fn(*mut ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_vtable {
        destroy: ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 0);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::IsEmpty(
                    this as *const ObjectStartBitmapTest,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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
    }
}

pub static ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_test_info_() {
    *ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f648);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetBitImpliesNonEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_f648::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test>::internal_new_dad7d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_SetBitImpliesNonEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitCheckBit_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitCheckBit_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest_SetBitCheckBit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_SetBitCheckBit_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_SetBitCheckBit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_SetBitCheckBit_Test_vtable {
        destroy: ObjectStartBitmapTest_SetBitCheckBit_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_SetBitCheckBit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_SetBitCheckBit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_SetBitCheckBit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_SetBitCheckBit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object_num: usize = 7;
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::CheckObjectAllocated(
                    this as *mut ObjectStartBitmapTest,
                    object_num,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(object_num)".as_ptr(),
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

pub static ObjectStartBitmapTest_SetBitCheckBit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_SetBitCheckBit_Test_test_info_() {
    *ObjectStartBitmapTest_SetBitCheckBit_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_455f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SetBitCheckBit".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        94,
                    );
                    t_2.live()
                },
                GetTypeId_ObjectStartBitmapTest(),
                SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                    94,
                ),
                SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                    94,
                ),
                unique_ptr_455f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_SetBitCheckBit_Test>>(
                        TestFactoryImpl::<ObjectStartBitmapTest_SetBitCheckBit_Test>::internal_new_5b539(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ObjectStartBitmapTest_SetBitCheckBit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitClearbitCheckBit_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test),
    pub Setup:
        unsafe fn(*mut ObjectStartBitmapTest_SetBitClearbitCheckBit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_vtable {
        destroy: ObjectStartBitmapTest_SetBitClearbitCheckBit_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_SetBitClearbitCheckBit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_SetBitClearbitCheckBit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_SetBitClearbitCheckBit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object_num: usize = 77;
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, object_num);
        ObjectStartBitmapTest::FreeObject(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::CheckObjectAllocated(
                    this as *mut ObjectStartBitmapTest,
                    object_num,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(object_num)".as_ptr(),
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
    }
}

pub static ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_test_info_() {
    *ObjectStartBitmapTest_SetBitClearbitCheckBit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2155);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetBitClearbitCheckBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_2155::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_SetBitClearbitCheckBit_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_SetBitClearbitCheckBit_Test>::internal_new_a6234(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_SetBitClearbitCheckBit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test),
    pub Setup: unsafe fn(
        *mut ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_vtable {
        destroy: ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object_num: usize = 123;
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, object_num);
        ObjectStartBitmapTest::FreeObject(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::IsEmpty(
                    this as *const ObjectStartBitmapTest,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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

pub static ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_test_info_() {
    *ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae45);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetBitClearBitImpliesEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_ae45::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test>::internal_new_1195b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_SetBitClearBitImpliesEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test),
    pub Setup:
        unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_vtable {
        destroy: ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::CheckObjectAllocated(
                    this as *mut ObjectStartBitmapTest,
                    3,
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(3)".as_ptr(),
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
        let mut count: usize = 0;
        ObjectStartBitmap::internal_Iterate_Lambda_Lambda_const_219_31a36(
            ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
            ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda { count: &raw mut count, this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"2u".as_ptr(), c"count".as_ptr(), &2, &raw const count);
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_test_info_() {
    *ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0993);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AdjacentObjectsAtBegin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_0993::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test>::internal_new_7898c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda {
    pub count: *mut usize,
    pub this_: *mut ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test,
}

impl ObjectStartBitmapTest_AdjacentObjectsAtBegin_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current: *mut u8) {
        if *(*this).count == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_ptr_u8_ptr(
                    &raw mut gtest_ar,
                    c"ObjectAddress(0)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::ObjectAddress((*this).this_ as *const ObjectStartBitmapTest, 0),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            121,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else if *(*this).count == 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_ptr_u8_ptr(
                    &raw mut gtest_ar,
                    c"ObjectAddress(1)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::ObjectAddress((*this).this_ as *const ObjectStartBitmapTest, 1),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test),
    pub Setup:
        unsafe fn(*mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_vtable {
        destroy: ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ObjectStartBitmapTest::AllocateObject(
            this as *mut ObjectStartBitmapTest,
            ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index,
        );
        ObjectStartBitmapTest::AllocateObject(
            this as *mut ObjectStartBitmapTest,
            ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index.wrapping_sub(1),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ObjectStartBitmapTest::CheckObjectAllocated(
                    this as *mut ObjectStartBitmapTest,
                    ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index.wrapping_sub(2),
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
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size_: 63,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(last_entry_index - 2)".as_ptr(),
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
        let mut count: usize = 0;
        ObjectStartBitmap::internal_Iterate_Lambda_Lambda_const_219_a8ab2(
            ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
            ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda { count: &raw mut count, this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"2u".as_ptr(), c"count".as_ptr(), &2, &raw const count);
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_test_info_() {
    *ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e056);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AdjacentObjectsAtEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                130,
            ),
            unique_ptr_e056::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test>::internal_new_fd197(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

pub const ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index: usize = 16383;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda {
    pub count: *mut usize,
    pub this_: *mut ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test,
}

impl ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, current: *mut u8) {
        if *(*this).count == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_ptr_u8_ptr(
                    &raw mut gtest_ar,
                    c"ObjectAddress(last_entry_index - 1)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::ObjectAddress(
                        (*this).this_ as *const ObjectStartBitmapTest,
                        ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index.wrapping_sub(1),
                    ),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        } else if *(*this).count == 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_ptr_u8_ptr(
                    &raw mut gtest_ar,
                    c"ObjectAddress(last_entry_index)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::ObjectAddress(
                        (*this).this_ as *const ObjectStartBitmapTest,
                        ObjectStartBitmapTest_AdjacentObjectsAtEnd_Test_TestBody_last_entry_index,
                    ),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderExact_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderExact_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderExact_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_FindHeaderExact_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_FindHeaderExact_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_FindHeaderExact_Test_vtable {
        destroy: ObjectStartBitmapTest_FindHeaderExact_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_FindHeaderExact_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_FindHeaderExact_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_FindHeaderExact_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_FindHeaderExact_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object_num: usize = 654;
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(object_num)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(object_num))".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, object_num),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::ObjectAddress(this as *const ObjectStartBitmapTest, object_num),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_FindHeaderExact_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_FindHeaderExact_Test_test_info_() {
    *ObjectStartBitmapTest_FindHeaderExact_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e957);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindHeaderExact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_e957::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_FindHeaderExact_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_FindHeaderExact_Test>::internal_new_ea974(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_FindHeaderExact_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderApproximate_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderApproximate_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test),
    pub Setup:
        unsafe fn(*mut ObjectStartBitmapTest_FindHeaderApproximate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_FindHeaderApproximate_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_FindHeaderApproximate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_FindHeaderApproximate_Test_vtable {
        destroy: ObjectStartBitmapTest_FindHeaderApproximate_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_FindHeaderApproximate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_FindHeaderApproximate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_FindHeaderApproximate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_FindHeaderApproximate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object_num: usize = 654;
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(object_num)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(object_num) + kInternalDelta)".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, object_num),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::ObjectAddress(this as *const ObjectStartBitmapTest, object_num)
                        .add(ObjectStartBitmapTest_FindHeaderApproximate_Test_TestBody_kInternalDelta),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_FindHeaderApproximate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_FindHeaderApproximate_Test_test_info_() {
    *ObjectStartBitmapTest_FindHeaderApproximate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_57aa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindHeaderApproximate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_57aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_FindHeaderApproximate_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_FindHeaderApproximate_Test>::internal_new_622d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_FindHeaderApproximate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

pub const ObjectStartBitmapTest_FindHeaderApproximate_Test_TestBody_kInternalDelta: usize = 37;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test),
    pub Setup: unsafe fn(
        *mut ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_vtable {
        destroy: ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 0);
        let hint_index = ObjectStartBitmapTest::ObjectAddress(
            this as *const ObjectStartBitmapTest,
            ObjectStartBitmap::MaxEntries().wrapping_sub(1),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(0)".as_ptr(),
                c"bitmap().FindHeader(hint_index)".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, 0),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint_index,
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_test_info_() {
    *ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bcc2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindHeaderIteratingWholeBitmap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_bcc2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test>,
                >(TestFactoryImpl::<
                    ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test,
                >::internal_new_9edb0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_FindHeaderIteratingWholeBitmap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderNextCell_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderNextCell_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderNextCell_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_FindHeaderNextCell_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_FindHeaderNextCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_FindHeaderNextCell_Test_vtable {
        destroy: ObjectStartBitmapTest_FindHeaderNextCell_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_FindHeaderNextCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_FindHeaderNextCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_FindHeaderNextCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_FindHeaderNextCell_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let kCellSize: usize = size_of::<u8>();
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, kCellSize.wrapping_sub(1));
        let hint = ObjectStartBitmapTest::ObjectAddress(this as *const ObjectStartBitmapTest, kCellSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(hint)".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, kCellSize.wrapping_sub(1)),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint,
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_FindHeaderNextCell_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_FindHeaderNextCell_Test_test_info_() {
    *ObjectStartBitmapTest_FindHeaderNextCell_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0f33);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindHeaderNextCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                169,
            ),
            unique_ptr_0f33::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_FindHeaderNextCell_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_FindHeaderNextCell_Test>::internal_new_70866(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_FindHeaderNextCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderSameCell_Test {
    pub base: ObjectStartBitmapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest_FindHeaderSameCell_Test_vtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test),
    pub SetUp: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test),
    pub TearDown: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test),
    pub TestBody: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test),
    pub Setup: unsafe fn(*mut ObjectStartBitmapTest_FindHeaderSameCell_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ObjectStartBitmapTest_FindHeaderSameCell_Test_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTest_FindHeaderSameCell_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTest_FindHeaderSameCell_Test_vtable {
        destroy: ObjectStartBitmapTest_FindHeaderSameCell_Test::dtor,
        delete: |p0| unsafe {
            ObjectStartBitmapTest_FindHeaderSameCell_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ObjectStartBitmapTest_FindHeaderSameCell_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ObjectStartBitmapTest_FindHeaderSameCell_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ObjectStartBitmapTest::ctor(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const ObjectStartBitmapTest_FindHeaderSameCell_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let kCellSize: usize = size_of::<u8>();
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::AllocateObject(this as *mut ObjectStartBitmapTest, kCellSize.wrapping_sub(1));
        let hint = ObjectStartBitmapTest::ObjectAddress(this as *const ObjectStartBitmapTest, kCellSize);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(hint)".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, kCellSize.wrapping_sub(1)),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint,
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(kCellSize - 1))".as_ptr(),
                &ObjectStartBitmapTest::ObjectHeader(this as *const ObjectStartBitmapTest, kCellSize.wrapping_sub(1)),
                &ObjectStartBitmap::FindHeader::<0>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::ObjectAddress(
                        this as *const ObjectStartBitmapTest,
                        kCellSize.wrapping_sub(1),
                    ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static ObjectStartBitmapTest_FindHeaderSameCell_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ObjectStartBitmapTest_FindHeaderSameCell_Test_test_info_() {
    *ObjectStartBitmapTest_FindHeaderSameCell_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8459);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FindHeaderSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTypeId_ObjectStartBitmapTest(),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_8459::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ObjectStartBitmapTest_FindHeaderSameCell_Test>>(
                    TestFactoryImpl::<ObjectStartBitmapTest_FindHeaderSameCell_Test>::internal_new_e392a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTest_FindHeaderSameCell_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectStartBitmapTest::dtor(this as *mut ObjectStartBitmapTest); }
}
