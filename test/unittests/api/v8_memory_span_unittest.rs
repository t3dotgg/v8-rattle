// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-memory-span-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::array::array_i32_10;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::copies::lib::span::span_i32;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_1a0d, make_unique_1c4f, make_unique_7a79, make_unique_9899, unique_ptr_136e, unique_ptr_2494,
    unique_ptr_5699, unique_ptr_64a9,
};
use crate::test_::unittests::copies::lib::array::array_i32_0;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Simple_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Simple_Test_vtable {
    pub destroy: unsafe fn(*mut MemorySpanTest_Simple_Test),
    pub delete: unsafe fn(*mut MemorySpanTest_Simple_Test),
    pub SetUp: unsafe fn(*mut MemorySpanTest_Simple_Test),
    pub TearDown: unsafe fn(*mut MemorySpanTest_Simple_Test),
    pub TestBody: unsafe fn(*mut MemorySpanTest_Simple_Test),
    pub Setup: unsafe fn(*mut MemorySpanTest_Simple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemorySpanTest_Simple_Test_VTABLE: rt::Const<(rt::VTable<MemorySpanTest_Simple_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTest_Simple_Test_vtable {
            destroy: MemorySpanTest_Simple_Test::dtor,
            delete: |p0| unsafe {
                MemorySpanTest_Simple_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemorySpanTest_Simple_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemorySpanTest_Simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemorySpanTest_Simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut v = rt::room!(vector_i32);
        vector_i32::ctor_initializer_list_i32(
            &raw mut v,
            initializer_list_i32 {
                __begin_: &[1i32, 2, 3, 4, 5, 6, 7, 8, 9, 10] as *const [i32; 10] as *const i32,
                __size_: 10,
            },
        );
        let _v = rt::guard(&raw mut v);
        let span = span_i32::new_7c8f(vector_i32::begin(&raw mut v), vector_i32::end(&raw mut v));
        let mut count: i32 = 0;
        let mut sum: i32 = 0;
        for i in rt::values(span.begin().__i_, span.end().__i_) {
            count = count.wrapping_add(1);
            sum = sum.wrapping_add(i);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"10".as_ptr(), c"count".as_ptr(), &10, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"55".as_ptr(), c"sum".as_ptr(), &55, &raw const sum);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static MemorySpanTest_Simple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemorySpanTest_Simple_Test_test_info_() {
    *MemorySpanTest_Simple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2494);
        string::ctor_0(t_1.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_2494::release({
                *t_4.p() = make_unique_9899();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTest_Simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut MemorySpanTest_Empty_Test),
    pub delete: unsafe fn(*mut MemorySpanTest_Empty_Test),
    pub SetUp: unsafe fn(*mut MemorySpanTest_Empty_Test),
    pub TearDown: unsafe fn(*mut MemorySpanTest_Empty_Test),
    pub TestBody: unsafe fn(*mut MemorySpanTest_Empty_Test),
    pub Setup: unsafe fn(*mut MemorySpanTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemorySpanTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<MemorySpanTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTest_Empty_Test_vtable {
            destroy: MemorySpanTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                MemorySpanTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemorySpanTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemorySpanTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemorySpanTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut empty = vector_i32::new();
        let _empty = rt::guard(&raw mut empty);
        let span = span_i32::new_7c8f(vector_i32::begin(&raw mut empty), vector_i32::end(&raw mut empty));
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i_, span.end().__i_) {
            count = count.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"count".as_ptr(), &0, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MemorySpanTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemorySpanTest_Empty_Test_test_info_() {
    *MemorySpanTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_64a9);
        string::ctor_0(t_1.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_64a9::release({
                *t_4.p() = make_unique_1a0d();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Reserved_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_Reserved_Test_vtable {
    pub destroy: unsafe fn(*mut MemorySpanTest_Reserved_Test),
    pub delete: unsafe fn(*mut MemorySpanTest_Reserved_Test),
    pub SetUp: unsafe fn(*mut MemorySpanTest_Reserved_Test),
    pub TearDown: unsafe fn(*mut MemorySpanTest_Reserved_Test),
    pub TestBody: unsafe fn(*mut MemorySpanTest_Reserved_Test),
    pub Setup: unsafe fn(*mut MemorySpanTest_Reserved_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemorySpanTest_Reserved_Test_VTABLE: rt::Const<(rt::VTable<MemorySpanTest_Reserved_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MemorySpanTest_Reserved_Test_vtable {
            destroy: MemorySpanTest_Reserved_Test::dtor,
            delete: |p0| unsafe {
                MemorySpanTest_Reserved_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MemorySpanTest_Reserved_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MemorySpanTest_Reserved_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemorySpanTest_Reserved_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut ready = vector_i32::new();
        let _ready = rt::guard(&raw mut ready);
        vector_i32::reserve(&raw mut ready, 10);
        let span = span_i32::new_7c8f(vector_i32::begin(&raw mut ready), vector_i32::end(&raw mut ready));
        let mut count: i32 = 0;
        for i in rt::values(span.begin().__i_, span.end().__i_) {
            count = count.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"count".as_ptr(), &0, &raw const count);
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MemorySpanTest_Reserved_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemorySpanTest_Reserved_Test_test_info_() {
    *MemorySpanTest_Reserved_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_136e);
        string::ctor_0(t_1.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Reserved".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                43,
            ),
            unique_ptr_136e::release({
                *t_4.p() = make_unique_1c4f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTest_Reserved_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_ImplicitConversions_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_ImplicitConversions_Test_vtable {
    pub destroy: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test),
    pub delete: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test),
    pub SetUp: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test),
    pub TearDown: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test),
    pub TestBody: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test),
    pub Setup: unsafe fn(*mut MemorySpanTest_ImplicitConversions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemorySpanTest_ImplicitConversions_Test_VTABLE: rt::Const<(
    rt::VTable<MemorySpanTest_ImplicitConversions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemorySpanTest_ImplicitConversions_Test_vtable {
        destroy: MemorySpanTest_ImplicitConversions_Test::dtor,
        delete: |p0| unsafe {
            MemorySpanTest_ImplicitConversions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemorySpanTest_ImplicitConversions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemorySpanTest_ImplicitConversions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const MemorySpanTest_ImplicitConversions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test = MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut a: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
            MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
                &raw const test,
                &span_i32::new_10(&raw mut a),
                10,
                55,
            );
        }
        let mut a = array_i32_10 { __elems_: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10] };
        MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
            &raw const test,
            &span_i32::new_i32_10(&raw mut a),
            10,
            55,
        );
        {
            let mut v = rt::room!(vector_i32);
            vector_i32::ctor_initializer_list_i32(
                &raw mut v,
                initializer_list_i32 {
                    __begin_: &[1i32, 2, 3, 4, 5, 6, 7, 8, 9, 10] as *const [i32; 10] as *const i32,
                    __size_: 10,
                },
            );
            let _v = rt::guard(&raw mut v);
            MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
                &raw const test,
                &span_i32::new_vector_i32_ref(&raw mut v),
                10,
                55,
            );
        }
        {
            let mut empty = rt::room!(array_i32_0);
            MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
                &raw const test,
                &span_i32::new_i32_0(&raw mut empty),
                0,
                0,
            );
        }
        {
            let mut empty = vector_i32::new();
            let _empty = rt::guard(&raw mut empty);
            MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
                &raw const test,
                &span_i32::new_vector_i32_ref(&raw mut empty),
                0,
                0,
            );
        }
        {
            let mut ready = vector_i32::new();
            let _ready = rt::guard(&raw mut ready);
            vector_i32::reserve(&raw mut ready, 10);
            MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda::call(
                &raw const test,
                &span_i32::new_vector_i32_ref(&raw mut ready),
                0,
                0,
            );
        }
    }
}

pub static MemorySpanTest_ImplicitConversions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemorySpanTest_ImplicitConversions_Test_test_info_() {
    *MemorySpanTest_ImplicitConversions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5699);
        string::ctor_0(t_1.p(), c"MemorySpanTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ImplicitConversions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_5699::release({
                *t_4.p() = make_unique_7a79();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemorySpanTest_ImplicitConversions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MemorySpanTest_ImplicitConversions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, span: *const span_i32, expected_count: i32, expected_sum: i32) {
        let mut count: i32 = 0;
        let mut sum: i32 = 0;
        for i in rt::values((*span).begin().__i_, (*span).end().__i_) {
            count = count.wrapping_add(1);
            sum = sum.wrapping_add(i);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected_count".as_ptr(),
                c"count".as_ptr(),
                &raw const expected_count,
                &raw const count,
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        65,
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
                c"expected_sum".as_ptr(),
                c"sum".as_ptr(),
                &raw const expected_sum,
                &raw const sum,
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
                        c"../../test/unittests/api/v8-memory-span-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}
