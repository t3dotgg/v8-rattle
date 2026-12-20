// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/string-builder-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0e38, unique_ptr_77a5, unique_ptr_f7ac};
use crate::lib::string::basic_string;
use crate::src::wasm::string_builder::{StringBuilder, op_shl_i32, op_shl_i8_ptr};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_const_i8_ptr_const_i8_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{CmpHelperSTREQ, GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_Simple_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_Simple_Test_vtable {
    pub destroy: unsafe fn(*mut StringBuilder_Simple_Test),
    pub delete: unsafe fn(*mut StringBuilder_Simple_Test),
    pub SetUp: unsafe fn(*mut StringBuilder_Simple_Test),
    pub TearDown: unsafe fn(*mut StringBuilder_Simple_Test),
    pub TestBody: unsafe fn(*mut StringBuilder_Simple_Test),
    pub Setup: unsafe fn(*mut StringBuilder_Simple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringBuilder_Simple_Test_VTABLE: rt::Const<(rt::VTable<StringBuilder_Simple_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringBuilder_Simple_Test_vtable {
            destroy: StringBuilder_Simple_Test::dtor,
            delete: |p0| unsafe {
                StringBuilder_Simple_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringBuilder_Simple_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringBuilder_Simple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StringBuilder_Simple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        op_shl_i8_ptr(
            op_shl_i32(op_shl_i8_ptr(op_shl_i8_ptr(sb, c"foo".as_ptr()), c"bar".as_ptr()), -42),
            c"\n".as_ptr(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_1, basic_string<i8>);
                CmpHelperSTREQ(
                    &raw mut gtest_ar,
                    c"std::string(sb.start(), sb.length()).c_str()".as_ptr(),
                    c"\"foobar-42\\n\"".as_ptr(),
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        <basic_string<i8>>::ctor_i8_ptr(
                            t_1.p(),
                            StringBuilder::start(sb),
                            StringBuilder::length(sb),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    }),
                    c"foobar-42\n".as_ptr(),
                );
            }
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
                        c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static StringBuilder_Simple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringBuilder_Simple_Test_test_info_() {
    *StringBuilder_Simple_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    12,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                12,
            ),
            unique_ptr_77a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringBuilder_Simple_Test>>(TestFactoryImpl::<
                    StringBuilder_Simple_Test,
                >::internal_new_ba87d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringBuilder_Simple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_DontLeak_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_DontLeak_Test_vtable {
    pub destroy: unsafe fn(*mut StringBuilder_DontLeak_Test),
    pub delete: unsafe fn(*mut StringBuilder_DontLeak_Test),
    pub SetUp: unsafe fn(*mut StringBuilder_DontLeak_Test),
    pub TearDown: unsafe fn(*mut StringBuilder_DontLeak_Test),
    pub TestBody: unsafe fn(*mut StringBuilder_DontLeak_Test),
    pub Setup: unsafe fn(*mut StringBuilder_DontLeak_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringBuilder_DontLeak_Test_VTABLE: rt::Const<(rt::VTable<StringBuilder_DontLeak_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringBuilder_DontLeak_Test_vtable {
            destroy: StringBuilder_DontLeak_Test::dtor,
            delete: |p0| unsafe {
                StringBuilder_DontLeak_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: StringBuilder_DontLeak_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl StringBuilder_DontLeak_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StringBuilder_DontLeak_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Should be bigger than StringBuilder::kStackSize = 256.
        let kMoreThanStackBufferSize: usize = 300;
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        let on_stack = StringBuilder::start(sb);
        StringBuilder::allocate(sb, kMoreThanStackBufferSize);
        let on_heap = StringBuilder::start(sb);
        // If this fails, then kMoreThanStackBufferSize was too small.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_const_i8_ptr_const_i8_ptr(
                &raw mut gtest_ar,
                c"on_stack".as_ptr(),
                c"on_heap".as_ptr(),
                &raw const on_stack,
                &raw const on_heap,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        // Still don't leak on further growth.
        StringBuilder::allocate(sb, 300 * 4);
    }
}

pub static StringBuilder_DontLeak_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringBuilder_DontLeak_Test_test_info_() {
    *StringBuilder_DontLeak_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f7ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontLeak".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                19,
            ),
            unique_ptr_f7ac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<StringBuilder_DontLeak_Test>>(TestFactoryImpl::<
                    StringBuilder_DontLeak_Test,
                >::internal_new_0920d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringBuilder_DontLeak_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_SuperLongStrings_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuilder_SuperLongStrings_Test_vtable {
    pub destroy: unsafe fn(*mut StringBuilder_SuperLongStrings_Test),
    pub delete: unsafe fn(*mut StringBuilder_SuperLongStrings_Test),
    pub SetUp: unsafe fn(*mut StringBuilder_SuperLongStrings_Test),
    pub TearDown: unsafe fn(*mut StringBuilder_SuperLongStrings_Test),
    pub TestBody: unsafe fn(*mut StringBuilder_SuperLongStrings_Test),
    pub Setup: unsafe fn(*mut StringBuilder_SuperLongStrings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static StringBuilder_SuperLongStrings_Test_VTABLE: rt::Const<(
    rt::VTable<StringBuilder_SuperLongStrings_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuilder_SuperLongStrings_Test_vtable {
        destroy: StringBuilder_SuperLongStrings_Test::dtor,
        delete: |p0| unsafe {
            StringBuilder_SuperLongStrings_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: StringBuilder_SuperLongStrings_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl StringBuilder_SuperLongStrings_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const StringBuilder_SuperLongStrings_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Should be bigger than StringBuilder::kChunkSize = 1024 * 1024.
        let kMoreThanChunkSize: usize = 2 * 1024 * 1024;
        rt::local!(sb, StringBuilder);
        StringBuilder::ctor(sb);
        let _sb = rt::guard(sb);
        let s = StringBuilder::allocate(sb, kMoreThanChunkSize);
        for i in 0..kMoreThanChunkSize {
            *s.add(i) = b'a' as i8;
        }
    }
}

pub static StringBuilder_SuperLongStrings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_StringBuilder_SuperLongStrings_Test_test_info_() {
    *StringBuilder_SuperLongStrings_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e38);
        <basic_string<i8>>::ctor_0(t_1.p(), c"StringBuilder".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SuperLongStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/string-builder-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_0e38::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<StringBuilder_SuperLongStrings_Test>>(TestFactoryImpl::<
                        StringBuilder_SuperLongStrings_Test,
                    >::internal_new_8024d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StringBuilder_SuperLongStrings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
