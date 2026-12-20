// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsobjects-unittest.cc

use crate::lib::memory::{
    UniquePtrRunJSObjectsTestArgumentsMappedTest, UniquePtrRunJSObjectsTestArgumentsRestTest,
    UniquePtrRunJSObjectsTestArgumentsUnmappedTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::copies::base::logging::cmp_eq_impl_f64;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_array, is_js_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithContext, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsMappedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSObjectsTestArgumentsMappedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a) { return arguments; })".as_ptr(), 0));
        let arguments = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            FunctionTester::call_with_arg1_object_handle(
                t,
                FunctionTester::new_number(t, 19.0),
                FunctionTester::new_number(t, 23.0),
                FunctionTester::new_number(t, 42.0),
                FunctionTester::new_number(t, 65.0),
            )
            .to_handle_checked(),
        ));
        check!(
            is_js_object(arguments.deref_3().base) && !is_js_array(arguments.deref_3().base),
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        check!(
            JSObject::has_sloppy_arguments_elements(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSObject>,
                    JSObject,
                    UnionHeapNumberBigInt,
                >(arguments.deref_3())
                .arrow()
            ),
            c"Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
            Isolate::factory((*t).isolate) as *mut FactoryBase<Factory>,
        ));
        let length = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate((*t).isolate, arguments, DirectHandle::<Name>::from_direct_handle(l))
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_f64(4, Object::number_value_object(length.deref_object()));
        rt::check!(_cmp, v8_fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSObjectsTestArgumentsMappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArgumentsMapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrRunJSObjectsTestArgumentsMappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSObjectsTestArgumentsMappedTest>>(TestFactoryImplVtable::<RunJSObjectsTestArgumentsMappedTest>::new_run_js_objects_test_arguments_mapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTestArgumentsMappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_OBJECTS_TEST_ARGUMENTS_MAPPED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsMappedTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_MAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsMappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTestArgumentsMappedTestVtable {
        destroy: RunJSObjectsTestArgumentsMappedTest::destroy,
        delete: |p0| unsafe {
            RunJSObjectsTestArgumentsMappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSObjectsTestArgumentsMappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsUnmappedTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSObjectsTestArgumentsUnmappedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a) { 'use strict'; return arguments; })".as_ptr(), 0));
        let arguments = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            FunctionTester::call_with_arg1_object_handle(
                t,
                FunctionTester::new_number(t, 19.0),
                FunctionTester::new_number(t, 23.0),
                FunctionTester::new_number(t, 42.0),
                FunctionTester::new_number(t, 65.0),
            )
            .to_handle_checked(),
        ));
        check!(
            is_js_object(arguments.deref_3().base) && !is_js_array(arguments.deref_3().base),
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        check!(
            !JSObject::has_sloppy_arguments_elements(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSObject>,
                    JSObject,
                    UnionHeapNumberBigInt,
                >(arguments.deref_3())
                .arrow()
            ),
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
            Isolate::factory((*t).isolate) as *mut FactoryBase<Factory>,
        ));
        let length = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate((*t).isolate, arguments, DirectHandle::<Name>::from_direct_handle(l))
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_f64(4, Object::number_value_object(length.deref_object()));
        rt::check!(_cmp, v8_fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_objects_test_arguments_unmapped_test_test_info() {
    *RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSObjectsTestArgumentsUnmappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArgumentsUnmapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrRunJSObjectsTestArgumentsUnmappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSObjectsTestArgumentsUnmappedTest>>(TestFactoryImplVtable::<RunJSObjectsTestArgumentsUnmappedTest>::new_run_js_objects_test_arguments_unmapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTestArgumentsUnmappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsUnmappedTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsUnmappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTestArgumentsUnmappedTestVtable {
        destroy: RunJSObjectsTestArgumentsUnmappedTest::destroy,
        delete: |p0| unsafe {
            RunJSObjectsTestArgumentsUnmappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSObjectsTestArgumentsUnmappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsRestTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunJSObjectsTestArgumentsRestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function(a, ...args) { return args; })".as_ptr(), 0));
        let arguments = DirectHandle::<UnionHeapNumberBigInt>::from_handle(cast::<
            Handle<Object>,
            Handle<UnionHeapNumberBigInt>,
            UnionHeapNumberBigInt,
            Object,
        >(
            FunctionTester::call_with_arg1_object_handle(
                t,
                FunctionTester::new_number(t, 19.0),
                FunctionTester::new_number(t, 23.0),
                FunctionTester::new_number(t, 42.0),
                FunctionTester::new_number(t, 65.0),
            )
            .to_handle_checked(),
        ));
        check!(
            is_js_object(arguments.deref_3().base) && is_js_array(arguments.deref_3().base),
            c"IsJSObject(*arguments) && IsJSArray(*arguments)"
        );
        check!(
            !JSObject::has_sloppy_arguments_elements(
                cast::<
                    TaggedUnion<UnionHeapNumberBigInt, TaggedObject>,
                    Tagged<JSObject>,
                    JSObject,
                    UnionHeapNumberBigInt,
                >(arguments.deref_3())
                .arrow()
            ),
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
            Isolate::factory((*t).isolate) as *mut FactoryBase<Factory>,
        ));
        let length = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate((*t).isolate, arguments, DirectHandle::<Name>::from_direct_handle(l))
                .to_handle_checked(),
        );
        let _cmp = cmp_eq_impl_f64(3, Object::number_value_object(length.deref_object()));
        rt::check!(_cmp, v8_fatal, c"3 == Object::NumberValue(*length)");
    }
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_js_objects_test_arguments_rest_test_test_info() {
    *RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunJSObjectsTestArgumentsRestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunJSObjectsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArgumentsRest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_test_with_context(),
            SuiteApiResolverTestWithContext::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolverTestWithContext::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrRunJSObjectsTestArgumentsRestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunJSObjectsTestArgumentsRestTest>>(TestFactoryImplVtable::<RunJSObjectsTestArgumentsRestTest>::new_run_js_objects_test_arguments_rest_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunJSObjectsTestArgumentsRestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsRestTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsRestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunJSObjectsTestArgumentsRestTestVtable {
        destroy: RunJSObjectsTestArgumentsRestTest::destroy,
        delete: |p0| unsafe {
            RunJSObjectsTestArgumentsRestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunJSObjectsTestArgumentsRestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
