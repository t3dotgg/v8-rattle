// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tracing/traced-value-unittest.cc

use crate::lib::memory::{
    UniquePtrTracedValueTestEscapingTest, UniquePtrTracedValueTestFlatDictionaryTest,
    UniquePtrTracedValueTestHierarchyTest, UniquePtrTracedValueTestLongStringsTest,
    UniquePtrTracedValueTestNestingTest, UniquePtrTracedValueTestNoDotPathExpansionTest,
    UniquePtrTracedValueTestUtf8Test, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::{add_copy, add_str_copy, add_str_string, string};
use crate::src::base::logging::v8_fatal;
use crate::src::tracing::traced_value::TracedValue;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestFlatDictionaryTest {
    pub base: TestWithIsolate,
}

impl TracedValueTestFlatDictionaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"int".as_ptr(), 2014);
        TracedValue::set_double(value.arrow(), c"double".as_ptr(), 0.0);
        TracedValue::set_boolean(value.arrow(), c"bool".as_ptr(), true);
        TracedValue::set_string_str(value.arrow(), c"string".as_ptr(), c"string".as_ptr());
        rt::scoped!(string, json = string::with_s(c"PREFIX".as_ptr(), rt::zeroed!(allocator<i8>)));
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let _cmp = cmp_eq_impl_str(
            c"PREFIX{\"int\":2014,\"double\":0,\"bool\":true,\"string\":\"string\"}".as_ptr(),
            &raw const json,
        );
        rt::check!(_cmp, v8_fatal, c"\"PREFIX{\\\"int\\\":2014,\\\"double\\\":0,\\\"bool\\\":true,\\\"string\\\":\" \"\\\"string\\\"}\" == json");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FlatDictionary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                13,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                13,
            ),
            UniquePtrTracedValueTestFlatDictionaryTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestFlatDictionaryTest>,
                    UniquePtrTracedValueTestFlatDictionaryTest,
                >(
                    TestFactoryImpl::<TracedValueTestFlatDictionaryTest>::new_traced_value_test_flat_dictionary_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestFlatDictionaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_FLAT_DICTIONARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestNoDotPathExpansionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_integer(value.arrow(), c"in.t".as_ptr(), 2014);
        TracedValue::set_double(value.arrow(), c"doub.le".as_ptr(), -20.25);
        TracedValue::set_boolean(value.arrow(), c"bo.ol".as_ptr(), true);
        TracedValue::set_string_str(value.arrow(), c"str.ing".as_ptr(), c"str.ing".as_ptr());
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let _cmp = cmp_eq_impl_str(
            c"{\"in.t\":2014,\"doub.le\":-20.25,\"bo.ol\":true,\"str.ing\":\"str.ing\"}".as_ptr(),
            &raw const json,
        );
        rt::check!(_cmp, v8_fatal, c"\"{\\\"in.t\\\":2014,\\\"doub.le\\\":-20.25,\\\"bo.ol\\\":true,\\\"str.ing\\\":\\\"str.\" \"ing\\\"}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_no_dot_path_expansion_test_test_info() {
    *TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoDotPathExpansion".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 27)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 27), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(), 27), UniquePtrTracedValueTestNoDotPathExpansionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedValueTestNoDotPathExpansionTest>, UniquePtrTracedValueTestNoDotPathExpansionTest>(TestFactoryImpl::<TracedValueTestNoDotPathExpansionTest>::new_traced_value_test_no_dot_path_expansion_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedValueTestNoDotPathExpansionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestHierarchyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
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
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let _cmp = cmp_eq_impl_str(c"{\"i0\":2014,\"dict1\":{\"i1\":2014,\"dict2\":{\"b2\":false},\"s1\":\"foo\"},\"d0\":0,\"d1\":10.5,\"b0\":true,\"a1\":[1,true,{\"i2\":3}],\"s0\":\"foo\",\"arr1\":[{},[],{}]}".as_ptr(), &raw const json);
        rt::check!(_cmp, v8_fatal, c"\"{\\\"i0\\\":2014,\\\"dict1\\\":{\\\"i1\\\":2014,\\\"dict2\\\":{\\\"b2\\\":false},\" \"\\\"s1\\\":\\\"foo\\\"},\\\"d0\\\":0,\\\"d1\\\":10.5,\\\"b0\\\":true,\\\"a1\\\":[1,true,{\\\"i2\\\":\" \"3}],\\\"s0\\\":\\\"foo\\\",\\\"arr1\\\":[{},[],{}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_hierarchy_test_test_info() {
    *TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Hierarchy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                41,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrTracedValueTestHierarchyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestHierarchyTest>,
                    UniquePtrTracedValueTestHierarchyTest,
                >(
                    TestFactoryImpl::<TracedValueTestHierarchyTest>::new_traced_value_test_hierarchy_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestHierarchyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_HIERARCHY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestNestingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, v0 = TracedValue::create());
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, v2 = TracedValue::create());
        TracedValue::set_string(
            v0.arrow(),
            c"s1".as_ptr(),
            &rt::scoped(string::with_s(c"Hello World!".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        TracedValue::set_value(v2.arrow(), c"v0".as_ptr(), v0.get());
        TracedValue::set_value(value.arrow(), c"v2".as_ptr(), v2.get());
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let _cmp = cmp_eq_impl_str(c"{\"v2\":{\"v0\":{\"s1\":\"Hello World!\"}}}".as_ptr(), &raw const json);
        rt::check!(_cmp, v8_fatal, c"\"{\\\"v2\\\":{\\\"v0\\\":{\\\"s1\\\":\\\"Hello World!\\\"}}}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_nesting_test_test_info() {
    *TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Nesting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                81,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                81,
            ),
            UniquePtrTracedValueTestNestingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestNestingTest>,
                    UniquePtrTracedValueTestNestingTest,
                >(
                    TestFactoryImpl::<TracedValueTestNestingTest>::new_traced_value_test_nesting_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestNestingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_NESTING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestLongStringsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            string,
            long_string = string::with_s(c"supercalifragilisticexpialidocious".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(
            string,
            long_string2 =
                string::with_s(c"0123456789012345678901234567890123456789".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::local!(long_string3, [i8; 4096]);
        for i in 0..rt::len(long_string3) {
            *(long_string3 as *mut i8).add(i) = (b'a' as usize + i % 26) as i8;
        }
        (*long_string3)[rt::len(long_string3) - 1] = 0;
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), c"short".as_ptr());
        TracedValue::set_string(value.arrow(), c"b".as_ptr(), &raw const long_string);
        TracedValue::begin_array_with_name(value.arrow(), c"c".as_ptr());
        TracedValue::append_string(value.arrow(), &raw const long_string2);
        TracedValue::append_string_str(value.arrow(), rt::EMPTY.as_ptr());
        TracedValue::begin_dictionary(value.arrow());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), long_string3 as *const i8);
        TracedValue::end_dictionary(value.arrow());
        TracedValue::end_array(value.arrow());
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let _cmp: bool = {
            rt::temp!(t, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_6, string);
            add_str_string(
                t_6.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_copy(
                                        t_4.p(),
                                        {
                                            add_str_string(
                                                t_5.p(),
                                                {
                                                    add_str_copy(
                                                        t.p(),
                                                        c"{\"a\":\"short\",\"b\":\"".as_ptr(),
                                                        &raw const long_string,
                                                    );
                                                    t.live()
                                                },
                                                c"\",\"c\":[\"".as_ptr(),
                                            );
                                            t_5.live()
                                        },
                                        &raw const long_string2,
                                    );
                                    t_4.live()
                                },
                                c"\",\"\",{\"a\":\"".as_ptr(),
                            );
                            t_3.live()
                        },
                        long_string3 as *const i8,
                    );
                    t_2.live()
                },
                c"\"}]}".as_ptr(),
            );
            cmp_eq_impl_string_2(t_6.live(), &raw const json)
        };
        rt::check!(_cmp, v8_fatal, c"\"{\\\"a\\\":\\\"short\\\",\\\"b\\\":\\\"\" + long_string + \"\\\",\\\"c\\\":[\\\"\" + long_string2 + \"\\\",\\\"\\\",{\\\"a\\\":\\\"\" + long_string3 + \"\\\"}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_long_strings_test_test_info() {
    *TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"LongStrings".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                94,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrTracedValueTestLongStringsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestLongStringsTest>,
                    UniquePtrTracedValueTestLongStringsTest,
                >(
                    TestFactoryImpl::<TracedValueTestLongStringsTest>::new_traced_value_test_long_strings_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestLongStringsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_LONG_STRINGS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestEscapingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let string1: *const i8 = c"abc\"'\\\\x\"y'z\n\t\x17".as_ptr();
        rt::scoped!(string, chars127 = string::new());
        let mut i: i32 = 1;
        while i <= 127 {
            string::add_assign_i8(&raw mut chars127, i as i8);
            i += 1;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), string1);
        TracedValue::set_string(value.arrow(), c"b".as_ptr(), &raw const chars127);
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        // Cannot use the expected value literal directly in CHECK_EQ
        // as it fails to process the # character on Windows.
        let expected: *const i8 = c"{\"a\":\"abc\\\"'\\\\\\\\x\\\"y'z\\n\\t\\u0017\",\"b\":\"\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\b\\t\\n\\u000B\\f\\r\\u000E\\u000F\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001A\\u001B\\u001C\\u001D\\u001E\\u001F !\\\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\\u007F\"}".as_ptr();
        let _cmp = cmp_eq_impl_str(expected, &raw const json);
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_escaping_test_test_info() {
    *TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Escaping".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                121,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrTracedValueTestEscapingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestEscapingTest>,
                    UniquePtrTracedValueTestEscapingTest,
                >(
                    TestFactoryImpl::<TracedValueTestEscapingTest>::new_traced_value_test_escaping_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestEscapingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_ESCAPING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
    pub base: TestWithIsolate,
}

impl TracedValueTestUtf8Test {
    pub unsafe fn test_body(this: *mut Self) {
        let string1: *const i8 = c"Люблю тебя, Петра творенье".as_ptr();
        let string2: *const i8 = c"☀☀⛿".as_ptr();
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::set_string_str(value.arrow(), c"a".as_ptr(), string1);
        TracedValue::set_string_str(value.arrow(), c"b".as_ptr(), string2);
        // Surrogate pair test. Smile emoji === U+1F601 === \xf0\x9f\x98\x81
        TracedValue::set_string_str(value.arrow(), c"c".as_ptr(), c"😁".as_ptr());
        rt::scoped!(string, json = string::new());
        TracedValue::append_as_trace_format(value.arrow(), &raw mut json);
        let expected: *const i8 = c"{\"a\":\"Люблю тебя, Петра творенье\",\"b\":\"☀☀⛿\",\"c\":\"😁\"}".as_ptr();
        let _cmp = cmp_eq_impl_str(expected, &raw const json);
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_utf8_test_test_info() {
    *TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedValueTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Utf8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                144,
            ))
            .0,
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrTracedValueTestUtf8Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedValueTestUtf8Test>,
                    UniquePtrTracedValueTestUtf8Test,
                >(
                    TestFactoryImpl::<TracedValueTestUtf8Test>::new_traced_value_test_utf8_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedValueTestUtf8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_VALUE_TEST_UTF8_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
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
