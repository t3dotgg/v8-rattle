// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/parse-decision-unittest.cc

use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::lib::memory::{
    UniquePtrI8Array, UniquePtrParseDecisionTestCommaFunctionSequenceTest,
    UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest,
    UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::UnorderedMapBoolString;
use crate::lib::utility::make_pair;
use crate::src::api::api::Utils;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::{script, string};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoScriptIterator};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_parse_decision_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Test specific cases of the lazy/eager-parse decision.
//
// Note that presently most unit tests for parsing are found in
// parsing-unittest.cc.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ParseDecisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const PARSE_DECISION_TEST_VTABLE.0.0.slots as *const rt::Table;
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

    #[inline]
    pub unsafe fn compile(this: *mut Self, source: *const i8) -> Local<Script> {
        MaybeLocal::<Script>::to_local_checked(&mut Script::compile(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source, NewStringType::Normal, -1)), std::ptr::null_mut::<ScriptOrigin>()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestVtable {
    pub destroy: unsafe fn(*mut ParseDecisionTest),
    pub delete: unsafe fn(*mut ParseDecisionTest),
    pub set_up: unsafe fn(*mut ParseDecisionTest),
    pub tear_down: unsafe fn(*mut ParseDecisionTest),
    pub test_body: unsafe fn(*mut ParseDecisionTest),
    pub setup: unsafe fn(*mut ParseDecisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_DECISION_TEST_VTABLE: rt::Const<(rt::VTable<ParseDecisionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParseDecisionTestVtable {
            destroy: ParseDecisionTest::destroy,
            delete: |p0| unsafe {
                ParseDecisionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Record the 'compiled' state of all top level functions.
pub unsafe fn get_top_level_function_info(
    isolate: *mut Isolate,
    script: Local<Script>,
    is_compiled: *mut UnorderedMapBoolString,
) {
    // Get the v8::internal::Script object from the API v8::Script.
    // The API object 'wraps' the compiled top-level function, not the i::Script.
    let toplevel_fn = Utils::open_direct_handle_script(Local::<Script>::deref(&raw const script));
    rt::local!(
        iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(
            isolate,
            cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(SharedFunctionInfo::script(
                JSFunction::shared(toplevel_fn.arrow().arrow().arrow()).arrow()
            ))
        )
    );
    let mut shared = SharedFunctionInfoScriptIterator::next(iterator);
    while !shared.base.is_null() {
        {
            rt::scoped!(
                UniquePtrI8Array,
                name = string::String::to_c_string(
                    cast::<Tagged<string::String>, Tagged<string::String>, string::String, string::String>(
                        SharedFunctionInfo::name(shared.arrow())
                    )
                    .arrow(),
                    std::ptr::null_mut::<usize>()
                )
            );
            UnorderedMapBoolString::insert_x_string(
                is_compiled,
                &mut make_pair::<*mut i8, bool>(name.get(), SharedFunctionInfo::is_compiled(shared.arrow())),
            );
        }
        shared = SharedFunctionInfoScriptIterator::next(iterator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestGetTopLevelFunctionInfoTest {
    pub base: ParseDecisionTest,
}

impl ParseDecisionTestGetTopLevelFunctionInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ParseDecisionTest::compile(this as *mut ParseDecisionTest, TEST_BODY_SRC.p() as *const i8), &raw mut is_compiled);
        // Test that our helper function get_top_level_function_info does what it claims:
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetTopLevelFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            get_type_id_parse_decision_test(),
            SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseDecisionTestGetTopLevelFunctionInfoTest>>(TestFactoryImplVtable::<ParseDecisionTestGetTopLevelFunctionInfoTest>::new_parse_decision_test_get_top_level_function_info_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SRC: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"function foo() { var a; }\n"));

impl ParseDecisionTestGetTopLevelFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParseDecisionTest::construct(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const PARSE_DECISION_TEST_GET_TOP_LEVEL_FUNCTION_INFO_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseDecisionTest::destroy(this as *mut ParseDecisionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestGetTopLevelFunctionInfoTestVtable {
    pub destroy: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest),
    pub delete: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest),
    pub set_up: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest),
    pub tear_down: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest),
    pub test_body: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest),
    pub setup: unsafe fn(*mut ParseDecisionTestGetTopLevelFunctionInfoTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_DECISION_TEST_GET_TOP_LEVEL_FUNCTION_INFO_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTestGetTopLevelFunctionInfoTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTestGetTopLevelFunctionInfoTestVtable {
        destroy: ParseDecisionTestGetTopLevelFunctionInfoTest::destroy,
        delete: |p0| unsafe {
            ParseDecisionTestGetTopLevelFunctionInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseDecisionTestGetTopLevelFunctionInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest {
    pub base: ParseDecisionTest,
}

impl ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Test parenthesized, exclaimed, and regular functions. Make sure these
        // occur both intermixed and after each other, to make sure the 'reset'
        // mechanism works.
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ParseDecisionTest::compile(this as *mut ParseDecisionTest, PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_BODY_SRC.p() as *const i8), &raw mut is_compiled);
    }
}

pub static PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_parse_decision_test_eagerly_compile_immediate_use_functions_test_test_info() {
    *PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EagerlyCompileImmediateUseFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_parse_decision_test(),
            SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest>>(TestFactoryImplVtable::<ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest>::new_parse_decision_test_eagerly_compile_immediate_use_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Test parenthesized, exclaimed, and regular functions. Make sure these
/// occur both intermixed and after each other, to make sure the 'reset'
/// mechanism works.
pub static PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_BODY_SRC: rt::Const<[i8; 274]> = rt::Const::new(rt::chars(b"function normal() { var a; }\n(function parenthesized() { var b; })()\n!function exclaimed() { var c; }() \nfunction normal2() { var d; }\n(function parenthesized2() { var e; })()\nfunction normal3() { var f; }\n!function exclaimed2() { var g; }() \nfunction normal4() { var h; }\n"));

impl ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParseDecisionTest::construct(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseDecisionTest::destroy(this as *mut ParseDecisionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestEagerlyCompileImmediateUseFunctionsTestVtable {
    pub destroy: unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest),
    pub delete: unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest),
    pub set_up: unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest),
    pub tear_down: unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest),
    pub test_body: unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest),
    pub setup:
        unsafe fn(*mut ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTestEagerlyCompileImmediateUseFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTestEagerlyCompileImmediateUseFunctionsTestVtable {
        destroy: ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest::destroy,
        delete: |p0| unsafe {
            ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestCommaFunctionSequenceTest {
    pub base: ParseDecisionTest,
}

impl ParseDecisionTestCommaFunctionSequenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), ParseDecisionTest::compile(this as *mut ParseDecisionTest, PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_BODY_SRC.p() as *const i8), &raw mut is_compiled);
    }
}

pub static PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_decision_test_comma_function_sequence_test_test_info() {
    *PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrParseDecisionTestCommaFunctionSequenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CommaFunctionSequence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            get_type_id_parse_decision_test(),
            SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                102,
            ),
            UniquePtrParseDecisionTestCommaFunctionSequenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ParseDecisionTestCommaFunctionSequenceTest>>(TestFactoryImplVtable::<ParseDecisionTestCommaFunctionSequenceTest>::new_parse_decision_test_comma_function_sequence_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_BODY_SRC: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"!function a(){}(),function b(){}(),function c(){}();"));

impl ParseDecisionTestCommaFunctionSequenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParseDecisionTest::construct(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseDecisionTest::destroy(this as *mut ParseDecisionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTestCommaFunctionSequenceTestVtable {
    pub destroy: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest),
    pub delete: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest),
    pub set_up: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest),
    pub tear_down: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest),
    pub test_body: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest),
    pub setup: unsafe fn(*mut ParseDecisionTestCommaFunctionSequenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTestCommaFunctionSequenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTestCommaFunctionSequenceTestVtable {
        destroy: ParseDecisionTestCommaFunctionSequenceTest::destroy,
        delete: |p0| unsafe {
            ParseDecisionTestCommaFunctionSequenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ParseDecisionTestCommaFunctionSequenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
