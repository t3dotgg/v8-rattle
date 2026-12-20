// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tracing/traced-value-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4d4d_94d4d, make_unique_T_712, unique_ptr_4639, unique_ptr_5dae, unique_ptr_6855, unique_ptr_9a02,
    unique_ptr_b7cb, unique_ptr_dac5,
};
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::tracing::traced_value::TracedValue;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_const_i8_ptr_string_ref, CmpEQImpl_string_ref_string_ref};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_8eb79;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_FlatDictionary_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_FlatDictionary_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_FlatDictionary_Test),
    pub delete: unsafe fn(*mut TracedValueTest_FlatDictionary_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_FlatDictionary_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_FlatDictionary_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_FlatDictionary_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_FlatDictionary_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_FlatDictionary_Test_VTABLE: rt::Const<(
    rt::VTable<TracedValueTest_FlatDictionary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueTest_FlatDictionary_Test_vtable {
        destroy: TracedValueTest_FlatDictionary_Test::dtor,
        delete: |p0| unsafe {
            TracedValueTest_FlatDictionary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedValueTest_FlatDictionary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedValueTest_FlatDictionary_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetInteger(value.op_arrow(), c"int".as_ptr(), 2014);
        TracedValue::SetDouble(value.op_arrow(), c"double".as_ptr(), 0.0);
        TracedValue::SetBoolean(value.op_arrow(), c"bool".as_ptr(), true);
        TracedValue::SetString(value.op_arrow(), c"string".as_ptr(), c"string".as_ptr());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor_0(json, c"PREFIX".as_ptr(), rt::zeroed!(allocator<i8>));
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
            c"PREFIX{\"int\":2014,\"double\":0,\"bool\":true,\"string\":\"string\"}".as_ptr(),
            json,
        );
        rt::check!(_cmp, V8_Fatal, c"\"PREFIX{\\\"int\\\":2014,\\\"double\\\":0,\\\"bool\\\":true,\\\"string\\\":\" \"\\\"string\\\"}\" == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TracedValueTest_FlatDictionary_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_FlatDictionary_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_FlatDictionary_Test_test_info_() {
    *TracedValueTest_FlatDictionary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dac5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlatDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_dac5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<TracedValueTest_FlatDictionary_Test>>(TestFactoryImpl::<
                        TracedValueTest_FlatDictionary_Test,
                    >::internal_new_3ac5b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_FlatDictionary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_NoDotPathExpansion_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_NoDotPathExpansion_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test),
    pub delete: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_NoDotPathExpansion_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_NoDotPathExpansion_Test_VTABLE: rt::Const<(
    rt::VTable<TracedValueTest_NoDotPathExpansion_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueTest_NoDotPathExpansion_Test_vtable {
        destroy: TracedValueTest_NoDotPathExpansion_Test::dtor,
        delete: |p0| unsafe {
            TracedValueTest_NoDotPathExpansion_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedValueTest_NoDotPathExpansion_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedValueTest_NoDotPathExpansion_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetInteger(value.op_arrow(), c"in.t".as_ptr(), 2014);
        TracedValue::SetDouble(value.op_arrow(), c"doub.le".as_ptr(), -20.25);
        TracedValue::SetBoolean(value.op_arrow(), c"bo.ol".as_ptr(), true);
        TracedValue::SetString(value.op_arrow(), c"str.ing".as_ptr(), c"str.ing".as_ptr());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
            c"{\"in.t\":2014,\"doub.le\":-20.25,\"bo.ol\":true,\"str.ing\":\"str.ing\"}".as_ptr(),
            json,
        );
        rt::check!(_cmp, V8_Fatal, c"\"{\\\"in.t\\\":2014,\\\"doub.le\\\":-20.25,\\\"bo.ol\\\":true,\\\"str.ing\\\":\\\"str.\" \"ing\\\"}\" == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TracedValueTest_NoDotPathExpansion_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_NoDotPathExpansion_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_NoDotPathExpansion_Test_test_info_() {
    *TracedValueTest_NoDotPathExpansion_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5dae);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"NoDotPathExpansion".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        27,
                    );
                    t_2.live()
                },
                internal_GetTypeId_TestWithIsolate_417_8eb79(),
                SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    27,
                ),
                SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    27,
                ),
                unique_ptr_5dae::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_NoDotPathExpansion_Test>>(
                        TestFactoryImpl::<TracedValueTest_NoDotPathExpansion_Test>::internal_new_69f6c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TracedValueTest_NoDotPathExpansion_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Hierarchy_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Hierarchy_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_Hierarchy_Test),
    pub delete: unsafe fn(*mut TracedValueTest_Hierarchy_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_Hierarchy_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_Hierarchy_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_Hierarchy_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_Hierarchy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_Hierarchy_Test_VTABLE: rt::Const<(rt::VTable<TracedValueTest_Hierarchy_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTest_Hierarchy_Test_vtable {
            destroy: TracedValueTest_Hierarchy_Test::dtor,
            delete: |p0| unsafe {
                TracedValueTest_Hierarchy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedValueTest_Hierarchy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedValueTest_Hierarchy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetInteger(value.op_arrow(), c"i0".as_ptr(), 2014);
        TracedValue::BeginDictionary_i8_ptr(value.op_arrow(), c"dict1".as_ptr());
        TracedValue::SetInteger(value.op_arrow(), c"i1".as_ptr(), 2014);
        TracedValue::BeginDictionary_i8_ptr(value.op_arrow(), c"dict2".as_ptr());
        TracedValue::SetBoolean(value.op_arrow(), c"b2".as_ptr(), false);
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::SetString(value.op_arrow(), c"s1".as_ptr(), c"foo".as_ptr());
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::SetDouble(value.op_arrow(), c"d0".as_ptr(), 0.0);
        TracedValue::SetDouble(value.op_arrow(), c"d1".as_ptr(), 10.5);
        TracedValue::SetBoolean(value.op_arrow(), c"b0".as_ptr(), true);
        TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"a1".as_ptr());
        TracedValue::AppendInteger(value.op_arrow(), 1);
        TracedValue::AppendBoolean(value.op_arrow(), true);
        TracedValue::BeginDictionary(value.op_arrow());
        TracedValue::SetInteger(value.op_arrow(), c"i2".as_ptr(), 3);
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::EndArray(value.op_arrow());
        TracedValue::SetString(value.op_arrow(), c"s0".as_ptr(), c"foo".as_ptr());
        TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"arr1".as_ptr());
        TracedValue::BeginDictionary(value.op_arrow());
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::BeginArray(value.op_arrow());
        TracedValue::EndArray(value.op_arrow());
        TracedValue::BeginDictionary(value.op_arrow());
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::EndArray(value.op_arrow());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(c"{\"i0\":2014,\"dict1\":{\"i1\":2014,\"dict2\":{\"b2\":false},\"s1\":\"foo\"},\"d0\":0,\"d1\":10.5,\"b0\":true,\"a1\":[1,true,{\"i2\":3}],\"s0\":\"foo\",\"arr1\":[{},[],{}]}".as_ptr(), json);
        rt::check!(_cmp, V8_Fatal, c"\"{\\\"i0\\\":2014,\\\"dict1\\\":{\\\"i1\\\":2014,\\\"dict2\\\":{\\\"b2\\\":false},\" \"\\\"s1\\\":\\\"foo\\\"},\\\"d0\\\":0,\\\"d1\\\":10.5,\\\"b0\\\":true,\\\"a1\\\":[1,true,{\\\"i2\\\":\" \"3}],\\\"s0\\\":\\\"foo\\\",\\\"arr1\\\":[{},[],{}]}\" == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TracedValueTest_Hierarchy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_Hierarchy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_Hierarchy_Test_test_info_() {
    *TracedValueTest_Hierarchy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4639);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Hierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                41,
            ),
            unique_ptr_4639::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_Hierarchy_Test>>(TestFactoryImpl::<
                    TracedValueTest_Hierarchy_Test,
                >::internal_new_7e318(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_Hierarchy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Nesting_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Nesting_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_Nesting_Test),
    pub delete: unsafe fn(*mut TracedValueTest_Nesting_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_Nesting_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_Nesting_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_Nesting_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_Nesting_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_Nesting_Test_VTABLE: rt::Const<(rt::VTable<TracedValueTest_Nesting_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTest_Nesting_Test_vtable {
            destroy: TracedValueTest_Nesting_Test::dtor,
            delete: |p0| unsafe {
                TracedValueTest_Nesting_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedValueTest_Nesting_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedValueTest_Nesting_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        let mut v0 = TracedValue::Create();
        let _v0 = rt::guard(&raw mut v0);
        let mut v2 = TracedValue::Create();
        let _v2 = rt::guard(&raw mut v2);
        {
            rt::temp!(t_1, basic_string<i8>);
            TracedValue::SetString_string_ref(v0.op_arrow(), c"s1".as_ptr(), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"Hello World!".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        TracedValue::SetValue(v2.op_arrow(), c"v0".as_ptr(), v0.get());
        TracedValue::SetValue(value.op_arrow(), c"v2".as_ptr(), v2.get());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_2 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_2, json);
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(c"{\"v2\":{\"v0\":{\"s1\":\"Hello World!\"}}}".as_ptr(), json);
        rt::check!(_cmp, V8_Fatal, c"\"{\\\"v2\\\":{\\\"v0\\\":{\\\"s1\\\":\\\"Hello World!\\\"}}}\" == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const TracedValueTest_Nesting_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_Nesting_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_Nesting_Test_test_info_() {
    *TracedValueTest_Nesting_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4d4d_94d4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Nesting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                81,
            ),
            __Cr_unique_ptr_4d4d_94d4d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_Nesting_Test>>(TestFactoryImpl::<
                    TracedValueTest_Nesting_Test,
                >::internal_new_00b76(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_Nesting_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_LongStrings_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_LongStrings_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_LongStrings_Test),
    pub delete: unsafe fn(*mut TracedValueTest_LongStrings_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_LongStrings_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_LongStrings_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_LongStrings_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_LongStrings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_LongStrings_Test_VTABLE: rt::Const<(rt::VTable<TracedValueTest_LongStrings_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTest_LongStrings_Test_vtable {
            destroy: TracedValueTest_LongStrings_Test::dtor,
            delete: |p0| unsafe {
                TracedValueTest_LongStrings_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedValueTest_LongStrings_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedValueTest_LongStrings_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(long_string, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            long_string,
            c"supercalifragilisticexpialidocious".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _long_string = rt::guard(long_string);
        rt::local!(long_string2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            long_string2,
            c"0123456789012345678901234567890123456789".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _long_string2 = rt::guard(long_string2);
        rt::local!(long_string3, [i8; 4096]);
        for i in 0..size_of::<[i8; 4096]>() {
            *(long_string3 as *mut i8).add(i) = (b'a' as usize).wrapping_add(i % 26) as i8;
        }
        (*long_string3)[4095] = 0;
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetString(value.op_arrow(), c"a".as_ptr(), c"short".as_ptr());
        TracedValue::SetString_string_ref(value.op_arrow(), c"b".as_ptr(), long_string);
        TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"c".as_ptr());
        TracedValue::AppendString_string_ref(value.op_arrow(), long_string2);
        TracedValue::AppendString(value.op_arrow(), rt::EMPTY.as_ptr());
        TracedValue::BeginDictionary(value.op_arrow());
        TracedValue::SetString(value.op_arrow(), c"a".as_ptr(), long_string3 as *const i8);
        TracedValue::EndDictionary(value.op_arrow());
        TracedValue::EndArray(value.op_arrow());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        let _cmp: bool = {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_2.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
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
                                                        c"{\"a\":\"short\",\"b\":\"".as_ptr(),
                                                        long_string,
                                                    );
                                                    t_7.live()
                                                },
                                                c"\",\"c\":[\"".as_ptr(),
                                            );
                                            t_6.live()
                                        },
                                        long_string2,
                                    );
                                    t_5.live()
                                },
                                c"\",\"\",{\"a\":\"".as_ptr(),
                            );
                            t_4.live()
                        },
                        long_string3 as *const i8,
                    );
                    t_3.live()
                },
                c"\"}]}".as_ptr(),
            );
            CmpEQImpl_string_ref_string_ref(t_2.live(), json)
        };
        rt::check!(_cmp, V8_Fatal, c"\"{\\\"a\\\":\\\"short\\\",\\\"b\\\":\\\"\" + long_string + \"\\\",\\\"c\\\":[\\\"\" + long_string2 + \"\\\",\\\"\\\",{\\\"a\\\":\\\"\" + long_string3 + \"\\\"}]}\" == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TracedValueTest_LongStrings_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_LongStrings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_LongStrings_Test_test_info_() {
    *TracedValueTest_LongStrings_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LongStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_9a02::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_LongStrings_Test>>(TestFactoryImpl::<
                    TracedValueTest_LongStrings_Test,
                >::internal_new_c7eb5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_LongStrings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Escaping_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Escaping_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_Escaping_Test),
    pub delete: unsafe fn(*mut TracedValueTest_Escaping_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_Escaping_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_Escaping_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_Escaping_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_Escaping_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_Escaping_Test_VTABLE: rt::Const<(rt::VTable<TracedValueTest_Escaping_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTest_Escaping_Test_vtable {
            destroy: TracedValueTest_Escaping_Test::dtor,
            delete: |p0| unsafe {
                TracedValueTest_Escaping_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedValueTest_Escaping_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedValueTest_Escaping_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let string1: *const i8 = c"abc\"'\\\\x\"y'z\n\t\x17".as_ptr();
        rt::local!(chars127, basic_string<i8>);
        <basic_string<i8>>::ctor(chars127);
        let _chars127 = rt::guard(chars127);
        let mut i: i32 = 1;
        while i <= 127 {
            <basic_string<i8>>::op_add_assign(chars127, i as i8);
            i = i.wrapping_add(1);
        }
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetString(value.op_arrow(), c"a".as_ptr(), string1);
        TracedValue::SetString_string_ref(value.op_arrow(), c"b".as_ptr(), chars127);
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        // Cannot use the expected value literal directly in CHECK_EQ
        // as it fails to process the # character on Windows.
        let expected: *const i8 = c"{\"a\":\"abc\\\"'\\\\\\\\x\\\"y'z\\n\\t\\u0017\",\"b\":\"\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\b\\t\\n\\u000B\\f\\r\\u000E\\u000F\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001A\\u001B\\u001C\\u001D\\u001E\\u001F !\\\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\\u007F\"}".as_ptr();
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(expected, json);
        rt::check!(_cmp, V8_Fatal, c"expected == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const TracedValueTest_Escaping_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_Escaping_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_Escaping_Test_test_info_() {
    *TracedValueTest_Escaping_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6855);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Escaping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_6855::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_Escaping_Test>>(TestFactoryImpl::<
                    TracedValueTest_Escaping_Test,
                >::internal_new_15494(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_Escaping_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Utf8_Test {
    pub base: TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTest_Utf8_Test_vtable {
    pub destroy: unsafe fn(*mut TracedValueTest_Utf8_Test),
    pub delete: unsafe fn(*mut TracedValueTest_Utf8_Test),
    pub SetUp: unsafe fn(*mut TracedValueTest_Utf8_Test),
    pub TearDown: unsafe fn(*mut TracedValueTest_Utf8_Test),
    pub TestBody: unsafe fn(*mut TracedValueTest_Utf8_Test),
    pub Setup: unsafe fn(*mut TracedValueTest_Utf8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedValueTest_Utf8_Test_VTABLE: rt::Const<(rt::VTable<TracedValueTest_Utf8_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTest_Utf8_Test_vtable {
            destroy: TracedValueTest_Utf8_Test::dtor,
            delete: |p0| unsafe {
                TracedValueTest_Utf8_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedValueTest_Utf8_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedValueTest_Utf8_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let string1: *const i8 = c"Люблю тебя, Петра творенье".as_ptr();
        let string2: *const i8 = c"☀☀⛿".as_ptr();
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::SetString(value.op_arrow(), c"a".as_ptr(), string1);
        TracedValue::SetString(value.op_arrow(), c"b".as_ptr(), string2);
        // Surrogate pair test. Smile emoji === U+1F601 === \xf0\x9f\x98\x81
        TracedValue::SetString(value.op_arrow(), c"c".as_ptr(), c"😁".as_ptr());
        rt::local!(json, basic_string<i8>);
        <basic_string<i8>>::ctor(json);
        let _json = rt::guard(json);
        let this_1 = value.op_arrow() as *const TracedValue;
        TracedValue::AppendAsTraceFormat(this_1, json);
        let expected: *const i8 = c"{\"a\":\"Люблю тебя, Петра творенье\",\"b\":\"☀☀⛿\",\"c\":\"😁\"}".as_ptr();
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(expected, json);
        rt::check!(_cmp, V8_Fatal, c"expected == json");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolate::v8_ctor_2cb12(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const TracedValueTest_Utf8_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedValueTest_Utf8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedValueTest_Utf8_Test_test_info_() {
    *TracedValueTest_Utf8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b7cb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Utf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            SuiteApiResolver::<TestWithIsolate>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<TestWithIsolate>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_b7cb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TracedValueTest_Utf8_Test>>(TestFactoryImpl::<
                    TracedValueTest_Utf8_Test,
                >::internal_new_a5dc2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTest_Utf8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithIsolate::v8_dtor_a815d(this as *mut TestWithIsolate); }
}
