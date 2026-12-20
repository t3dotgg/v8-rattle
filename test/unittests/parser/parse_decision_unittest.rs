// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/parse-decision-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::lib::memory::{
    UniquePtrArray_2, UniquePtrParseDecisionTestCommaFunctionSequenceTest,
    UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest,
    UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest, allocator, make_unique,
};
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
use crate::src::objects::tagged::Tagged;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_parse_decision_test;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

// Test specific cases of the lazy/eager-parse decision.
//
// Note that presently most unit tests for parsing are found in
// parsing-unittest.cc.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest {
    pub base: TestWithContext,
}

impl ParseDecisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(PARSE_DECISION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self, source: *const i8) -> Local<Script> {
        MaybeLocal::<Script>::to_local_checked_script(&mut Script::compile(
            TestWithContext::context(this as *const TestWithContext),
            MaybeLocal::to_local_checked(&mut String::new_from_utf8(
                TestWithIsolate::isolate(this as *const TestWithIsolate),
                source,
                NewStringType::Normal,
                -1,
            )),
            ptr::null_mut(),
        ))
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
        type_info: ptr::null(),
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
    let toplevel_fn = Utils::open_direct_handle_script(Local::deref(&raw const script));
    rt::local!(
        iterator = SharedFunctionInfoScriptIterator::construct_with_isolate(
            isolate,
            cast::<script::Script, HeapObject, _, Tagged<script::Script>>(SharedFunctionInfo::script(
                JSFunction::shared(toplevel_fn.arrow().arrow().arrow()).arrow()
            ))
        )
    );
    let mut shared = SharedFunctionInfoScriptIterator::next(iterator);
    while !shared.base.is_null() {
        {
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name = string::String::to_c_string(cast::<string::String, string::String, _, Tagged<string::String>>(SharedFunctionInfo::name(shared.arrow())).arrow(), ptr::null_mut()));
            UnorderedMapBoolString::insert_value_bool(
                is_compiled,
                &mut make_pair(name.get(), SharedFunctionInfo::is_compiled(shared.arrow())),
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
        if !V8_FLAGS.lazy.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ParseDecisionTest::compile(this as *mut ParseDecisionTest, TEST_BODY_SRC.p() as *const i8),
            &raw mut is_compiled,
        );
        // Test that our helper function get_top_level_function_info does what it claims:
        // DCHECK(is_compiled.find("foo") != is_compiled.end());
        // DCHECK(is_compiled.find("bar") == is_compiled.end());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_value(c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GetTopLevelFunctionInfo".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 57)).0, get_type_id_parse_decision_test(), SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 57), SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 57), UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest::release(&mut rt::scoped(make_unique::<_, UniquePtrParseDecisionTestGetTopLevelFunctionInfoTest>(TestFactoryImpl::<ParseDecisionTestGetTopLevelFunctionInfoTest>::new_parse_decision_test_get_top_level_function_info_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_SRC: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"function foo() { var a; }\n"));

impl ParseDecisionTestGetTopLevelFunctionInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParseDecisionTest::construct(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) = rt::table!(PARSE_DECISION_TEST_GET_TOP_LEVEL_FUNCTION_INFO_TEST_VTABLE);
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
    type_info: ptr::null(),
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
        if !V8_FLAGS.lazy.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        // Test parenthesized, exclaimed, and regular functions. Make sure these
        // occur both intermixed and after each other, to make sure the 'reset'
        // mechanism works.
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ParseDecisionTest::compile(
                this as *mut ParseDecisionTest,
                PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_BODY_SRC.p() as *const i8,
            ),
            &raw mut is_compiled,
        );
        // DCHECK(is_compiled["parenthesized"]);
        // DCHECK(is_compiled["parenthesized2"]);
        // DCHECK(is_compiled["exclaimed"]);
        // DCHECK(is_compiled["exclaimed2"]);
        // DCHECK(!is_compiled["normal"]);
        // DCHECK(!is_compiled["normal2"]);
        // DCHECK(!is_compiled["normal3"]);
        // DCHECK(!is_compiled["normal4"]);
    }
}

pub static PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_parse_decision_test_eagerly_compile_immediate_use_functions_test_test_info() {
    *PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_value(c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EagerlyCompileImmediateUseFunctions".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 71)).0, get_type_id_parse_decision_test(), SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 71), SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 71), UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest::release(&mut rt::scoped(make_unique::<_, UniquePtrParseDecisionTestEagerlyCompileImmediateUseFunctionsTest>(TestFactoryImpl::<ParseDecisionTestEagerlyCompileImmediateUseFunctionsTest>::new_parse_decision_test_eagerly_compile_immediate_use_functions_test())).0) as *mut TestFactoryBase)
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
            rt::table!(PARSE_DECISION_TEST_EAGERLY_COMPILE_IMMEDIATE_USE_FUNCTIONS_TEST_VTABLE);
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
    type_info: ptr::null(),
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
        if !V8_FLAGS.lazy.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::i_isolate(this as *const TestWithIsolate)));
        rt::scoped!(UnorderedMapBoolString, is_compiled = UnorderedMapBoolString::new());
        get_top_level_function_info(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            ParseDecisionTest::compile(
                this as *mut ParseDecisionTest,
                PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_BODY_SRC.p() as *const i8,
            ),
            &raw mut is_compiled,
        );
        // DCHECK(is_compiled["a"]);
        // DCHECK(is_compiled["b"]);
        // DCHECK(is_compiled["c"]);
    }
}

pub static PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_parse_decision_test_comma_function_sequence_test_test_info() {
    *PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(crate::lib::string::string::with_value(c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CommaFunctionSequence".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(crate::lib::string::string::with_value(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 102)).0, get_type_id_parse_decision_test(), SuiteApiResolver::<ParseDecisionTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 102), SuiteApiResolver::<ParseDecisionTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(), 102), UniquePtrParseDecisionTestCommaFunctionSequenceTest::release(&mut rt::scoped(make_unique::<_, UniquePtrParseDecisionTestCommaFunctionSequenceTest>(TestFactoryImpl::<ParseDecisionTestCommaFunctionSequenceTest>::new_parse_decision_test_comma_function_sequence_test())).0) as *mut TestFactoryBase)
    };
}

pub static PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_TEST_BODY_SRC: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"!function a(){}(),function b(){}(),function c(){}();"));

impl ParseDecisionTestCommaFunctionSequenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ParseDecisionTest::construct(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) = rt::table!(PARSE_DECISION_TEST_COMMA_FUNCTION_SEQUENCE_TEST_VTABLE);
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
    type_info: ptr::null(),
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
