// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/tracing/traced-value-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrTracedValueTestEscapingTest, UniquePtrTracedValueTestFlatDictionaryTest,
    UniquePtrTracedValueTestHierarchyTest, UniquePtrTracedValueTestLongStringsTest,
    UniquePtrTracedValueTestNestingTest, UniquePtrTracedValueTestNoDotPathExpansionTest,
    UniquePtrTracedValueTestUtf8Test, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::{add_str_copy, add_string, add_string_string_copy, string};
use crate::src::base::logging::v8_fatal;
use crate::src::tracing::traced_value::TracedValue;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestFlatDictionaryTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestFlatDictionaryTest, base: TestWithIsolate);

impl TracedValueTestFlatDictionaryTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_integer(c"int".p(), 2014);
        value.set_double(c"double".p(), 0.0);
        value.set_boolean(c"bool".p(), true);
        value.set_string_str(c"string".p(), c"string".p());
        rt::scoped!(string, json = string::with_value(c"PREFIX".p(), rt::zeroed!(allocator<i8>)));
        value.append_as_trace_format(json.p());
        let _cmp =
            cmp_eq_impl_str(c"PREFIX{\"int\":2014,\"double\":0,\"bool\":true,\"string\":\"string\"}".p(), json.p());
        rt::check!(_cmp, v8_fatal, c"\"PREFIX{\\\"int\\\":2014,\\\"double\\\":0,\\\"bool\\\":true,\\\"string\\\":\" \"\\\"string\\\"}\" == json");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FlatDictionary".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    13,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                13,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                13,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestFlatDictionaryTest>(
                    TestFactoryImpl::<TracedValueTestFlatDictionaryTest>::new_traced_value_test_flat_dictionary_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestFlatDictionaryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_FLAT_DICTIONARY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: TracedValueTestFlatDictionaryTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNoDotPathExpansionTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestNoDotPathExpansionTest, base: TestWithIsolate);

impl TracedValueTestNoDotPathExpansionTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_integer(c"in.t".p(), 2014);
        value.set_double(c"doub.le".p(), -20.25);
        value.set_boolean(c"bo.ol".p(), true);
        value.set_string_str(c"str.ing".p(), c"str.ing".p());
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        let _cmp =
            cmp_eq_impl_str(c"{\"in.t\":2014,\"doub.le\":-20.25,\"bo.ol\":true,\"str.ing\":\"str.ing\"}".p(), json.p());
        rt::check!(_cmp, v8_fatal, c"\"{\\\"in.t\\\":2014,\\\"doub.le\\\":-20.25,\\\"bo.ol\\\":true,\\\"str.ing\\\":\\\"str.\" \"ing\\\"}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_no_dot_path_expansion_test_test_info() {
    *TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoDotPathExpansion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/tracing/traced-value-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/tracing/traced-value-unittest.cc".p(), 27), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/tracing/traced-value-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestNoDotPathExpansionTest>(TestFactoryImpl::<TracedValueTestNoDotPathExpansionTest>::new_traced_value_test_no_dot_path_expansion_test())).0).release().cast())
    };
}

impl TracedValueTestNoDotPathExpansionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_VALUE_TEST_NO_DOT_PATH_EXPANSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: TracedValueTestNoDotPathExpansionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestHierarchyTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestHierarchyTest, base: TestWithIsolate);

impl TracedValueTestHierarchyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_integer(c"i0".p(), 2014);
        value.begin_dictionary_with_name(c"dict1".p());
        value.set_integer(c"i1".p(), 2014);
        value.begin_dictionary_with_name(c"dict2".p());
        value.set_boolean(c"b2".p(), false);
        value.end_dictionary();
        value.set_string_str(c"s1".p(), c"foo".p());
        value.end_dictionary();
        value.set_double(c"d0".p(), 0.0);
        value.set_double(c"d1".p(), 10.5);
        value.set_boolean(c"b0".p(), true);
        value.begin_array_with_name(c"a1".p());
        value.append_integer(1);
        value.append_boolean(true);
        value.begin_dictionary();
        value.set_integer(c"i2".p(), 3);
        value.end_dictionary();
        value.end_array();
        value.set_string_str(c"s0".p(), c"foo".p());
        value.begin_array_with_name(c"arr1".p());
        value.begin_dictionary();
        value.end_dictionary();
        value.begin_array();
        value.end_array();
        value.begin_dictionary();
        value.end_dictionary();
        value.end_array();
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        let _cmp = cmp_eq_impl_str(c"{\"i0\":2014,\"dict1\":{\"i1\":2014,\"dict2\":{\"b2\":false},\"s1\":\"foo\"},\"d0\":0,\"d1\":10.5,\"b0\":true,\"a1\":[1,true,{\"i2\":3}],\"s0\":\"foo\",\"arr1\":[{},[],{}]}".p(), json.p());
        rt::check!(_cmp, v8_fatal, c"\"{\\\"i0\\\":2014,\\\"dict1\\\":{\\\"i1\\\":2014,\\\"dict2\\\":{\\\"b2\\\":false},\" \"\\\"s1\\\":\\\"foo\\\"},\\\"d0\\\":0,\\\"d1\\\":10.5,\\\"b0\\\":true,\\\"a1\\\":[1,true,{\\\"i2\\\":\" \"3}],\\\"s0\\\":\\\"foo\\\",\\\"arr1\\\":[{},[],{}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_hierarchy_test_test_info() {
    *TRACED_VALUE_TEST_HIERARCHY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Hierarchy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    41,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                41,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                41,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestHierarchyTest>(
                    TestFactoryImpl::<TracedValueTestHierarchyTest>::new_traced_value_test_hierarchy_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestHierarchyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_HIERARCHY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TracedValueTestHierarchyTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestNestingTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestNestingTest, base: TestWithIsolate);

impl TracedValueTestNestingTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, v0 = TracedValue::create());
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, v2 = TracedValue::create());
        v0.set_string(
            c"s1".p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"Hello World!".p(), rt::zeroed!(allocator<i8>))).0),
        );
        v2.set_value(c"v0".p(), v0.get());
        value.set_value(c"v2".p(), v2.get());
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        let _cmp = cmp_eq_impl_str(c"{\"v2\":{\"v0\":{\"s1\":\"Hello World!\"}}}".p(), json.p());
        rt::check!(_cmp, v8_fatal, c"\"{\\\"v2\\\":{\\\"v0\\\":{\\\"s1\\\":\\\"Hello World!\\\"}}}\" == json");
    }
}

pub static TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_nesting_test_test_info() {
    *TRACED_VALUE_TEST_NESTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Nesting".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    81,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                81,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                81,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestNestingTest>(
                    TestFactoryImpl::<TracedValueTestNestingTest>::new_traced_value_test_nesting_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestNestingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_NESTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TracedValueTestNestingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestLongStringsTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestLongStringsTest, base: TestWithIsolate);

impl TracedValueTestLongStringsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            string,
            long_string = string::with_value(c"supercalifragilisticexpialidocious".p(), rt::zeroed!(allocator<i8>))
        );
        rt::scoped!(
            string,
            long_string2 =
                string::with_value(c"0123456789012345678901234567890123456789".p(), rt::zeroed!(allocator<i8>))
        );
        rt::local!(long_string3, [i8; 4096]);
        for i in 0..rt::len(long_string3) {
            *long_string3.cast::<i8>().add(i).m() = (b'a' as usize + i % 26) as i8;
        }
        long_string3.m()[rt::len(long_string3) - 1] = 0;
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"a".p(), c"short".p());
        value.set_string(c"b".p(), long_string.p());
        value.begin_array_with_name(c"c".p());
        value.append_string(long_string2.p());
        value.append_string_str(Ptr::new(rt::EMPTY.as_ptr()));
        value.begin_dictionary();
        value.set_string_str(c"a".p(), long_string3.cast());
        value.end_dictionary();
        value.end_array();
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        let _cmp: bool = {
            rt::object!(string, t = add_str_copy(c"{\"a\":\"short\",\"b\":\"".p(), long_string.p()));
            rt::object!(string, t_5 = add_string(t, c"\",\"c\":[\"".p()));
            rt::object!(string, t_4 = add_string_string_copy(t_5, long_string2.p()));
            rt::object!(string, t_3 = add_string(t_4, c"\",\"\",{\"a\":\"".p()));
            rt::object!(string, t_2 = add_string(t_3, long_string3.cast()));
            rt::object!(string, t_6 = add_string(t_2, c"\"}]}".p()));
            cmp_eq_impl_string_2(t_6, json.p())
        };
        rt::check!(_cmp, v8_fatal, c"\"{\\\"a\\\":\\\"short\\\",\\\"b\\\":\\\"\" + long_string + \"\\\",\\\"c\\\":[\\\"\" + long_string2 + \"\\\",\\\"\\\",{\\\"a\\\":\\\"\" + long_string3 + \"\\\"}]}\" == json");
    }
}

pub static TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_long_strings_test_test_info() {
    *TRACED_VALUE_TEST_LONG_STRINGS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LongStrings".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    94,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                94,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                94,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestLongStringsTest>(
                    TestFactoryImpl::<TracedValueTestLongStringsTest>::new_traced_value_test_long_strings_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestLongStringsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_LONG_STRINGS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TracedValueTestLongStringsTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestEscapingTest {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestEscapingTest, base: TestWithIsolate);

impl TracedValueTestEscapingTest {
    pub unsafe fn test_body(&self) {
        let string1 = c"abc\"'\\\\x\"y'z\n\t\x17".p();
        rt::scoped!(string, chars127 = string::new());
        let mut i: i32 = 1;
        while i <= 127 {
            chars127.add_assign_i8(i as i8);
            i += 1;
        }
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"a".p(), string1);
        value.set_string(c"b".p(), chars127.p());
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        // Cannot use the expected value literal directly in CHECK_EQ
        // as it fails to process the # character on Windows.
        let expected = c"{\"a\":\"abc\\\"'\\\\\\\\x\\\"y'z\\n\\t\\u0017\",\"b\":\"\\u0001\\u0002\\u0003\\u0004\\u0005\\u0006\\u0007\\b\\t\\n\\u000B\\f\\r\\u000E\\u000F\\u0010\\u0011\\u0012\\u0013\\u0014\\u0015\\u0016\\u0017\\u0018\\u0019\\u001A\\u001B\\u001C\\u001D\\u001E\\u001F !\\\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\\u007F\"}".p();
        let _cmp = cmp_eq_impl_str(expected, json.p());
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_escaping_test_test_info() {
    *TRACED_VALUE_TEST_ESCAPING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Escaping".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                121,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestEscapingTest>(
                    TestFactoryImpl::<TracedValueTestEscapingTest>::new_traced_value_test_escaping_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestEscapingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_ESCAPING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TracedValueTestEscapingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedValueTestUtf8Test {
    pub base: TestWithIsolate,
}

rt::derives!(TracedValueTestUtf8Test, base: TestWithIsolate);

impl TracedValueTestUtf8Test {
    pub unsafe fn test_body(&self) {
        let string1 = c"Люблю тебя, Петра творенье".p();
        let string2 = c"☀☀⛿".p();
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.set_string_str(c"a".p(), string1);
        value.set_string_str(c"b".p(), string2);
        // Surrogate pair test. Smile emoji === U+1F601 === \xf0\x9f\x98\x81
        value.set_string_str(c"c".p(), c"😁".p());
        rt::scoped!(string, json = string::new());
        value.append_as_trace_format(json.p());
        let expected = c"{\"a\":\"Люблю тебя, Петра творенье\",\"b\":\"☀☀⛿\",\"c\":\"😁\"}".p();
        let _cmp = cmp_eq_impl_str(expected, json.p());
        rt::check!(_cmp, v8_fatal, c"expected == json");
    }
}

pub static TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_value_test_utf8_test_test_info() {
    *TRACED_VALUE_TEST_UTF8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedValueTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Utf8".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    144,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                144,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/tracing/traced-value-unittest.cc".p(),
                144,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedValueTestUtf8Test>(TestFactoryImpl::<
                    TracedValueTestUtf8Test,
                >::new_traced_value_test_utf8_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedValueTestUtf8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_VALUE_TEST_UTF8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: TracedValueTestUtf8TestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
