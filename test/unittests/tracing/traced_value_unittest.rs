// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tracing/traced-value-unittest.cc

use crate::lib::memory::{
    UniquePtrTracedValue, UniquePtrTracedValueTestEscapingTest, UniquePtrTracedValueTestFlatDictionaryTest,
    UniquePtrTracedValueTestHierarchyTest, UniquePtrTracedValueTestLongStringsTest,
    UniquePtrTracedValueTestNestingTest, UniquePtrTracedValueTestNoDotPathExpansionTest,
    UniquePtrTracedValueTestUtf8Test, allocator, make_unique,
};
use crate::lib::string::{add_move, add_move_str, add_str, basic_string};
use crate::src::base::logging::v8_fatal;
use crate::src::tracing::traced_value::TracedValue;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestFlatDictionaryTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestFlatDictionaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"int".as_ptr(), 2014);
        TracedValue::set_double(value.arrow(), c"double".as_ptr(), 0.0);
        TracedValue::set_boolean(value.arrow(), c"bool".as_ptr(), true);
        TracedValue::set_string_str(value.arrow(), c"string".as_ptr(), c"string".as_ptr());
        rt::object!(
            basic_string<i8>,
            json = <basic_string<i8>>::construct_with_s(c"PREFIX".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let _cmp =
            cmp_eq_impl_str(c"PREFIX{\"int\":2014,\"double\":0,\"bool\":true,\"string\":\"string\"}".as_ptr(), json);
        rt::check!(_cmp, v8_fatal, c"\"PREFIX{\\\"int\\\":2014,\\\"double\\\":0,\\\"bool\\\":true,\\\"string\\\":\" \"\\\"string\\\"}\" == json");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestFlatDictionaryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FlatDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 13
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 13
            ),
            UniquePtrTracedValueTestFlatDictionaryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestFlatDictionaryTest>>(TestFactoryImplVtable::<TracedValueTestFlatDictionaryTest>::new_traced_value_test_flat_dictionary_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestFlatDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_FLAT_DICTIONARY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestFlatDictionaryTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestFlatDictionaryTest),
    pub delete: unsafe fn(*mut TracedValueTestFlatDictionaryTest),
    pub set_up: unsafe fn(*mut TracedValueTestFlatDictionaryTest),
    pub tear_down: unsafe fn(*mut TracedValueTestFlatDictionaryTest),
    pub test_body: unsafe fn(*mut TracedValueTestFlatDictionaryTest),
    pub setup: unsafe fn(*mut TracedValueTestFlatDictionaryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_FLAT_DICTIONARY_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedValueTestFlatDictionaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueTestFlatDictionaryTestVtable {
        destroy: TracedValueTestFlatDictionaryTest::destroy,
        delete: |p0| unsafe {
            TracedValueTestFlatDictionaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedValueTestFlatDictionaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNoDotPathExpansionTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestNoDotPathExpansionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"in.t".as_ptr(), 2014);
        TracedValue::set_double(value.arrow(), c"doub.le".as_ptr(), -20.25);
        TracedValue::set_boolean(value.arrow(), c"bo.ol".as_ptr(), true);
        TracedValue::set_string_str(value.arrow(), c"str.ing".as_ptr(), c"str.ing".as_ptr());
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let _cmp = cmp_eq_impl_str(
            c"{\"in.t\":2014,\"doub.le\":-20.25,\"bo.ol\":true,\"str.ing\":\"str.ing\"}".as_ptr(),
            json,
        );
        rt::check!(_cmp, v8_fatal, c"\"{\\\"in.t\\\":2014,\\\"doub.le\\\":-20.25,\\\"bo.ol\\\":true,\\\"str.ing\\\":\\\"str.\" \"ing\\\"}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_no_dot_path_expansion_test_test_info() {
    *TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestNoDotPathExpansionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NoDotPathExpansion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 27
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 27
            ),
            UniquePtrTracedValueTestNoDotPathExpansionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestNoDotPathExpansionTest>>(TestFactoryImplVtable::<TracedValueTestNoDotPathExpansionTest>::new_traced_value_test_no_dot_path_expansion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestNoDotPathExpansionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNoDotPathExpansionTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest),
    pub delete: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest),
    pub set_up: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest),
    pub tear_down: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest),
    pub test_body: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest),
    pub setup: unsafe fn(*mut TracedValueTestNoDotPathExpansionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedValueTestNoDotPathExpansionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedValueTestNoDotPathExpansionTestVtable {
        destroy: TracedValueTestNoDotPathExpansionTest::destroy,
        delete: |p0| unsafe {
            TracedValueTestNoDotPathExpansionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedValueTestNoDotPathExpansionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestHierarchyTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestHierarchyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"i0".as_ptr(), 2014);
        TracedValue::begin_dictionary_with_name(value.arrow(), c"dict1".as_ptr());
        TracedValue::set_integer(value.arrow(), c"i1".as_ptr(), 2014);
        TracedValue::begin_dictionary_with_name(value.arrow(), c"dict2".as_ptr());
        TracedValue::set_boolean(value.arrow(), c"b2".as_ptr(), false);
        TracedValue::end_dictionary(value.arrow());
        TracedValue::set_string_str(value.arrow(), c"s1".as_ptr(), c"foo".as_ptr());
        TracedValue::end_dictionary(value.arrow());
        TracedValue::set_double(value.arrow(), c"d0".as_ptr(), 0.0);
        TracedValue::set_double(value.arrow(), c"d1".as_ptr(), 10.5);
        TracedValue::set_boolean(value.arrow(), c"b0".as_ptr(), true);
        TracedValue::begin_array_with_name(value.arrow(), c"a1".as_ptr());
        TracedValue::append_integer(value.arrow(), 1);
        TracedValue::append_boolean(value.arrow(), true);
        TracedValue::begin_dictionary(value.arrow());
        TracedValue::set_integer(value.arrow(), c"i2".as_ptr(), 3);
        TracedValue::end_dictionary(value.arrow());
        TracedValue::end_array(value.arrow());
        TracedValue::set_string_str(value.arrow(), c"s0".as_ptr(), c"foo".as_ptr());
        TracedValue::begin_array_with_name(value.arrow(), c"arr1".as_ptr());
        TracedValue::begin_dictionary(value.arrow());
        TracedValue::end_dictionary(value.arrow());
        TracedValue::begin_array(value.arrow());
        TracedValue::end_array(value.arrow());
        TracedValue::begin_dictionary(value.arrow());
        TracedValue::end_dictionary(value.arrow());
        TracedValue::end_array(value.arrow());
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let _cmp = cmp_eq_impl_str(c"{\"i0\":2014,\"dict1\":{\"i1\":2014,\"dict2\":{\"b2\":false},\"s1\":\"foo\"},\"d0\":0,\"d1\":10.5,\"b0\":true,\"a1\":[1,true,{\"i2\":3}],\"s0\":\"foo\",\"arr1\":[{},[],{}]}".as_ptr(), json);
        rt::check!(_cmp, v8_fatal, c"\"{\\\"i0\\\":2014,\\\"dict1\\\":{\\\"i1\\\":2014,\\\"dict2\\\":{\\\"b2\\\":false},\" \"\\\"s1\\\":\\\"foo\\\"},\\\"d0\\\":0,\\\"d1\\\":10.5,\\\"b0\\\":true,\\\"a1\\\":[1,true,{\\\"i2\\\":\" \"3}],\\\"s0\\\":\\\"foo\\\",\\\"arr1\\\":[{},[],{}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_hierarchy_test_test_info() {
    *TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestHierarchyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Hierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 41
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 41
            ),
            UniquePtrTracedValueTestHierarchyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestHierarchyTest>>(
                    TestFactoryImplVtable::<TracedValueTestHierarchyTest>::new_traced_value_test_hierarchy_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestHierarchyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_HIERARCHY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestHierarchyTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestHierarchyTest),
    pub delete: unsafe fn(*mut TracedValueTestHierarchyTest),
    pub set_up: unsafe fn(*mut TracedValueTestHierarchyTest),
    pub tear_down: unsafe fn(*mut TracedValueTestHierarchyTest),
    pub test_body: unsafe fn(*mut TracedValueTestHierarchyTest),
    pub setup: unsafe fn(*mut TracedValueTestHierarchyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_HIERARCHY_TEST_VTABLE: rt::Const<(rt::VTable<TracedValueTestHierarchyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTestHierarchyTestVtable {
            destroy: TracedValueTestHierarchyTest::destroy,
            delete: |p0| unsafe {
                TracedValueTestHierarchyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedValueTestHierarchyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNestingTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestNestingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        rt::scoped!(UniquePtrTracedValue, v0 = TracedValue::create());
        rt::scoped!(UniquePtrTracedValue, v2 = TracedValue::create());
        {
            rt::temp!(t, basic_string<i8>);
            TracedValue::set_string(v0.arrow(), c"s1".as_ptr(), {
                <basic_string<i8>>::construct_with_s(t.p(), c"Hello World!".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        TracedValue::set_value(v2.arrow(), c"v0".as_ptr(), v0.get());
        TracedValue::set_value(value.arrow(), c"v2".as_ptr(), v2.get());
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let _cmp = cmp_eq_impl_str(c"{\"v2\":{\"v0\":{\"s1\":\"Hello World!\"}}}".as_ptr(), json);
        rt::check!(_cmp, v8_fatal, c"\"{\\\"v2\\\":{\\\"v0\\\":{\\\"s1\\\":\\\"Hello World!\\\"}}}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_nesting_test_test_info() {
    *TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestNestingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Nesting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 81
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 81
            ),
            UniquePtrTracedValueTestNestingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestNestingTest>>(
                    TestFactoryImplVtable::<TracedValueTestNestingTest>::new_traced_value_test_nesting_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestNestingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_NESTING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNestingTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestNestingTest),
    pub delete: unsafe fn(*mut TracedValueTestNestingTest),
    pub set_up: unsafe fn(*mut TracedValueTestNestingTest),
    pub tear_down: unsafe fn(*mut TracedValueTestNestingTest),
    pub test_body: unsafe fn(*mut TracedValueTestNestingTest),
    pub setup: unsafe fn(*mut TracedValueTestNestingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_NESTING_TEST_VTABLE: rt::Const<(rt::VTable<TracedValueTestNestingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTestNestingTestVtable {
            destroy: TracedValueTestNestingTest::destroy,
            delete: |p0| unsafe {
                TracedValueTestNestingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedValueTestNestingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestLongStringsTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestLongStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            long_string = <basic_string<i8>>::construct_with_s(
                c"supercalifragilisticexpialidocious".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(
            basic_string<i8>,
            long_string2 = <basic_string<i8>>::construct_with_s(
                c"0123456789012345678901234567890123456789".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::local!(long_string3, [i8; 4096]);
        for i in 0..size_of::<[i8; 4096]>() {
            *(long_string3 as *mut i8).add(i) = (b'a' as usize + i % 26) as i8;
        }
        (*long_string3)[4095] = 0;
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), c"short".as_ptr());
        TracedValue::set_string(value.arrow(), c"b".as_ptr(), long_string);
        TracedValue::begin_array_with_name(value.arrow(), c"c".as_ptr());
        TracedValue::append_string(value.arrow(), long_string2);
        TracedValue::append_string_str(value.arrow(), rt::EMPTY.as_ptr());
        TracedValue::begin_dictionary(value.arrow());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), long_string3 as *const i8);
        TracedValue::end_dictionary(value.arrow());
        TracedValue::end_array(value.arrow());
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move(
                                        t_5.p(),
                                        {
                                            add_move_str(
                                                t_6.p(),
                                                {
                                                    add_str(t.p(), c"{\"a\":\"short\",\"b\":\"".as_ptr(), long_string);
                                                    t.live()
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
            cmp_eq_impl_string_2(t_2.live(), json)
        };
        rt::check!(_cmp, v8_fatal, c"\"{\\\"a\\\":\\\"short\\\",\\\"b\\\":\\\"\" + long_string + \"\\\",\\\"c\\\":[\\\"\" + long_string2 + \"\\\",\\\"\\\",{\\\"a\\\":\\\"\" + long_string3 + \"\\\"}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_long_strings_test_test_info() {
    *TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestLongStringsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LongStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 94
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 94
            ),
            UniquePtrTracedValueTestLongStringsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestLongStringsTest>>(
                    TestFactoryImplVtable::<TracedValueTestLongStringsTest>::new_traced_value_test_long_strings_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestLongStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_LONG_STRINGS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestLongStringsTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestLongStringsTest),
    pub delete: unsafe fn(*mut TracedValueTestLongStringsTest),
    pub set_up: unsafe fn(*mut TracedValueTestLongStringsTest),
    pub tear_down: unsafe fn(*mut TracedValueTestLongStringsTest),
    pub test_body: unsafe fn(*mut TracedValueTestLongStringsTest),
    pub setup: unsafe fn(*mut TracedValueTestLongStringsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_LONG_STRINGS_TEST_VTABLE: rt::Const<(rt::VTable<TracedValueTestLongStringsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTestLongStringsTestVtable {
            destroy: TracedValueTestLongStringsTest::destroy,
            delete: |p0| unsafe {
                TracedValueTestLongStringsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedValueTestLongStringsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestEscapingTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestEscapingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let string1: *const i8 = c"abc\"'\\\\x\"y'z\n\t\x17".as_ptr();
        rt::object!(basic_string<i8>, chars127 = <basic_string<i8>>::construct());
        let mut i: i32 = 1;
        while i <= 127 {
            <basic_string<i8>>::add_assign_i8(chars127, i as i8);
            i += 1;
        }
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), string1);
        TracedValue::set_string(value.arrow(), c"b".as_ptr(), chars127);
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        // Cannot use the expected value literal directly in CHECK_EQ
        // as it fails to process the # character on Windows.
        let expected: *const i8 = c"{\"a\":\"abc\\\"'\\\\\\\\x\\\"y'z\\n\\t\\u0017\",\"b\":\"\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\b\\t\\n\\u000B\\f\\r\\u000E\\u000F\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001A\\u001B\\u001C\\u001D\\u001E\\u001F !\\\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\\u007F\"}".as_ptr();
        let _cmp = cmp_eq_impl_str(expected, json);
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_escaping_test_test_info() {
    *TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestEscapingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Escaping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 121
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 121
            ),
            UniquePtrTracedValueTestEscapingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TracedValueTestEscapingTest>>(
                    TestFactoryImplVtable::<TracedValueTestEscapingTest>::new_traced_value_test_escaping_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestEscapingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const TRACED_VALUE_TEST_ESCAPING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestEscapingTestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestEscapingTest),
    pub delete: unsafe fn(*mut TracedValueTestEscapingTest),
    pub set_up: unsafe fn(*mut TracedValueTestEscapingTest),
    pub tear_down: unsafe fn(*mut TracedValueTestEscapingTest),
    pub test_body: unsafe fn(*mut TracedValueTestEscapingTest),
    pub setup: unsafe fn(*mut TracedValueTestEscapingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_ESCAPING_TEST_VTABLE: rt::Const<(rt::VTable<TracedValueTestEscapingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTestEscapingTestVtable {
            destroy: TracedValueTestEscapingTest::destroy,
            delete: |p0| unsafe {
                TracedValueTestEscapingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedValueTestEscapingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestUtf8Test {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl TracedValueTestUtf8Test {
    pub unsafe fn test_body(this: *mut Self) {
        let string1: *const i8 = c"Люблю тебя, Петра творенье".as_ptr();
        let string2: *const i8 = c"☀☀⛿".as_ptr();
        rt::scoped!(UniquePtrTracedValue, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), string1);
        TracedValue::set_string_str(value.arrow(), c"b".as_ptr(), string2);
        // Surrogate pair test. Smile emoji === U+1F601 === \xf0\x9f\x98\x81
        TracedValue::set_string_str(value.arrow(), c"c".as_ptr(), c"😁".as_ptr());
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let object = value.arrow() as *const TracedValue;
        TracedValue::append_as_trace_format(object, json);
        let expected: *const i8 = c"{\"a\":\"Люблю тебя, Петра творенье\",\"b\":\"☀☀⛿\",\"c\":\"😁\"}".as_ptr();
        let _cmp = cmp_eq_impl_str(expected, json);
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_utf8_test_test_info() {
    *TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTracedValueTestUtf8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Utf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 144
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 144
            ),
            UniquePtrTracedValueTestUtf8Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<TracedValueTestUtf8Test>>(TestFactoryImplVtable::<
                        TracedValueTestUtf8Test,
                    >::new_traced_value_test_utf8_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const TRACED_VALUE_TEST_UTF8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestUtf8TestVtable {
    pub destroy: unsafe fn(*mut TracedValueTestUtf8Test),
    pub delete: unsafe fn(*mut TracedValueTestUtf8Test),
    pub set_up: unsafe fn(*mut TracedValueTestUtf8Test),
    pub tear_down: unsafe fn(*mut TracedValueTestUtf8Test),
    pub test_body: unsafe fn(*mut TracedValueTestUtf8Test),
    pub setup: unsafe fn(*mut TracedValueTestUtf8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_VALUE_TEST_UTF8_TEST_VTABLE: rt::Const<(rt::VTable<TracedValueTestUtf8TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedValueTestUtf8TestVtable {
            destroy: TracedValueTestUtf8Test::destroy,
            delete: |p0| unsafe {
                TracedValueTestUtf8Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedValueTestUtf8Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
