// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/preparser-unittest.cc

use std::ptr;
use crate::imports::stdout;
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrPreParserTestDefaultExpressionIsNotThisTest, UniquePtrPreParserTestLazyFunctionLengthTest,
    UniquePtrPreParserTestPreParserScopeAnalysisTest, UniquePtrPreParserTestProducingAndConsumingByteDataTest,
    UniquePtrPreParserTestRegress753896Test, UniquePtrPreParserTestTopLevelArrowFunctionsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_3, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::ReportStatisticsMode;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::ScriptEventType;
use crate::src::copies::base::logging::cmp_eq_impl_i32;
use crate::src::handles::handles::{DirectHandle, DirectHandleString, Handle, HandleScope, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::{parse_function, parse_program};
use crate::src::parsing::preparse_data::{ConsumedPreparseData, PreparseDataBuilderByteData};
use crate::src::parsing::preparse_data_impl::{BaseConsumedPreparseDataByteData, ReadingScope, ZoneVectorWrapper};
use crate::src::parsing::preparser::PreParserExpression;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_pre_parser_test;
use crate::test_::unittests::parser::scope_test_helper::ScopeTestHelper;
use crate::test_::unittests::parser::unicode_helpers::utf8_length_helper;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub type SkipTests = u32;
pub const DONT_SKIP: SkipTests = 0;
/// Skip if the test function declares itself strict, otherwise don't skip.
pub const SKIP_STRICT_FUNCTION: SkipTests = 1;
/// Skip if there's a "use strict" directive above the test.
pub const SKIP_STRICT_OUTER: SkipTests = 1 << 1;
pub const SKIP_ARROW: SkipTests = 1 << 2;
pub const SKIP_STRICT: SkipTests = SKIP_STRICT_FUNCTION | SKIP_STRICT_OUTER;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreciseMaybeAssigned {
    YES,
    NO,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest {
    pub base: TestWithNativeContext,
}

rt::derives!(PreParserTest, base: TestWithNativeContext);

impl PreParserTest {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PRE_PARSER_TEST_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestVtable {
    pub destroy: unsafe fn(*mut PreParserTest),
    pub delete: unsafe fn(*mut PreParserTest),
    pub set_up: unsafe fn(*mut PreParserTest),
    pub tear_down: unsafe fn(*mut PreParserTest),
    pub test_body: unsafe fn(*mut PreParserTest),
    pub setup: unsafe fn(*mut PreParserTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_VTABLE: rt::Const<(rt::VTable<PreParserTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestLazyFunctionLengthTest {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestLazyFunctionLengthTest, base: PreParserTest);

impl PreParserTestLazyFunctionLengthTest {
    pub unsafe fn test_body(&self) {
        let script_source = c"function lazy(a, b, c) { } lazy".p();
        let lazy_function = <DirectHandle<JSFunction>>::from_handle(self.run_js_js_function(script_source));
        let shared =
            <DirectHandle<SharedFunctionInfo>>::with_object(lazy_function.shared(), TestWithIsolate::i_isolate(self));
        let _cmp = cmp_eq_impl_i32(3, shared.length());
        rt::check!(_cmp, v8_fatal, c"3 == shared->length()");
        let length = DirectHandle::<Smi, Handle<Smi>>::from_handle(self.run_js_smi(c"lazy.length".p()));
        let mut value: i32 = 0;
        check!(
            Object::to_int32_object(TaggedObject::from_tagged_impl(length.deref_smi().base), value.p()),
            c"Object::ToInt32(*length, &value)"
        );
        check_eq!(3, value, c"3 == value");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"LazyFunctionLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/preparser-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 49)).0), get_type_id_pre_parser_test(), SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 49), SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 49), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPreParserTestLazyFunctionLengthTest>(TestFactoryImpl::<PreParserTestLazyFunctionLengthTest>::new_pre_parser_test_lazy_function_length_test())).0).release().cast())
    };
}

impl PreParserTestLazyFunctionLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PRE_PARSER_TEST_LAZY_FUNCTION_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestLazyFunctionLengthTestVtable {
    pub destroy: unsafe fn(*mut PreParserTestLazyFunctionLengthTest),
    pub delete: unsafe fn(*mut PreParserTestLazyFunctionLengthTest),
    pub set_up: unsafe fn(*mut PreParserTestLazyFunctionLengthTest),
    pub tear_down: unsafe fn(*mut PreParserTestLazyFunctionLengthTest),
    pub test_body: unsafe fn(*mut PreParserTestLazyFunctionLengthTest),
    pub setup: unsafe fn(*mut PreParserTestLazyFunctionLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_LAZY_FUNCTION_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<PreParserTestLazyFunctionLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestLazyFunctionLengthTestVtable {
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
pub struct PreParserTestPreParserScopeAnalysisTest {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestPreParserScopeAnalysisTest, base: PreParserTest);

impl PreParserTestPreParserScopeAnalysisTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        // Normal case (test function at the laziness boundary):
        // Arrow functions (they can never be at the laziness boundary):
        // Repeat the above mentioned cases with global 'use strict'
        // ... and with the test function declaring itself strict:
        // Methods containing skippable functions.
        // Corner case: function expression with name "arguments".
        // FIXME(marja): Generators and async functions
        let mut outers: [TestBodyOuter; 11] = [TestBodyOuter { code: c"function test(%s) { %s function skippable() { } } test;".p(), strict_outer: false, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"var test2 = function test(%s) { %s function skippable() { } }; test2".p(), strict_outer: false, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"function test() { (%s) => { %s }; function skippable() { } } test;".p(), strict_outer: false, strict_test_function: false, arrow: true }, TestBodyOuter { code: c"'use strict'; function test(%s) { %s function skippable() { } } test;".p(), strict_outer: true, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"'use strict'; var test2 = function test(%s) { %s \nfunction skippable() { } }; test2".p(), strict_outer: true, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"'use strict'; function test() { (%s) => { %s };\nfunction skippable() { } } test;".p(), strict_outer: true, strict_test_function: false, arrow: true }, TestBodyOuter { code: c"function test(%s) { 'use strict'; %s function skippable() { } } test;".p(), strict_outer: false, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"var test2 = function test(%s) { 'use strict'; %s \nfunction skippable() { } }; test2".p(), strict_outer: false, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"function test() { 'use strict'; (%s) => { %s };\nfunction skippable() { } } test;".p(), strict_outer: false, strict_test_function: true, arrow: true }, TestBodyOuter { code: c"function get_method() {\n  class MyClass { test_method(%s) { %s function skippable() { } } }\n  var o = new MyClass(); return o.test_method;\n}\nget_method();".p(), strict_outer: true, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"var test = function arguments(%s) { %s function skippable() { } };\ntest;\n".p(), strict_outer: false, strict_test_function: false, arrow: false }];
        // Simple cases
        // Var declarations and assignments.
        // Let declarations and assignments.
        // Const declarations.
        // Functions.
        // Redeclarations.
        // Shadowing declarations.
        // Variables deeper in the subscopes (scopes without variables inbetween).
        // Arguments and this.
        // Variable called "arguments"
        // Destructuring declarations.
        // Referencing the function variable.
        // Assigning to the function variable.
        // Evals.
        // Standard for loops.
        // For of loops
        // For in loops
        // Destructuring loop variable
        // Skippable function in loop header
        // Loops without declarations
        // Block functions (potentially sloppy).
        // (Potentially sloppy) block function shadowing a catch variable.
        // Simple parameters.
        // Duplicate parameters.
        // If the function declares itself strict, non-simple parameters aren't
        // allowed.
        // Rest parameter.
        // Default parameters.
        // Destructuring parameters. Because of the search space explosion, we
        // cannot test all interesting cases. Let's try to test a relevant subset.
        // Nesting destructuring.
        // Complicated params.
        // Complicated cases from bugs.
        // Destructuring rest. Because we can.
        // Default parameters for destruring parameters.
        // Default parameters inside destruring parameters.
        // Locals shadowing parameters.
        // Locals shadowing destructuring parameters and the rest parameter.
        // Hoisted sloppy block function shadowing a parameter.
        // FIXME(marja): why is maybe_assigned inaccurate?
        // Sloppy eval in default parameter.
        // Sloppy eval in arrow function parameter list which is inside another
        // arrow function parameter list.
        // Sloppy eval in a function body with non-simple parameters.
        // Catch variable
        // Shadowing the catch variable
        // Classes
        rt::local!(inners, [TestBodyInner; 369]);
        *inners.cast::<TestBodyInner>().m() = TestBodyInner::new(c"var1;".p());
        *inners.cast::<TestBodyInner>().add(1).m() = TestBodyInner::new(c"var1 = 5;".p());
        *inners.cast::<TestBodyInner>().add(2).m() = TestBodyInner::new(c"if (true) {}".p());
        *inners.cast::<TestBodyInner>().add(3).m() = TestBodyInner::new(c"function f1() {}".p());
        *inners.cast::<TestBodyInner>().add(4).m() = TestBodyInner::new(c"test;".p());
        *inners.cast::<TestBodyInner>().add(5).m() = TestBodyInner::new(c"test2;".p());
        *inners.cast::<TestBodyInner>().add(6).m() = TestBodyInner::new(c"var var1;".p());
        *inners.cast::<TestBodyInner>().add(7).m() = TestBodyInner::new(c"var var1; var1 = 5;".p());
        *inners.cast::<TestBodyInner>().add(8).m() =
            TestBodyInner::with_skip_and_precise(c"if (true) { var var1; }".p(), DONT_SKIP, PreciseMaybeAssigned::NO);
        *inners.cast::<TestBodyInner>().add(9).m() = TestBodyInner::new(c"if (true) { var var1; var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(10).m() = TestBodyInner::new(c"var var1; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(11).m() =
            TestBodyInner::new(c"var var1; var1 = 5; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(12).m() = TestBodyInner::new(c"var var1; function f() { var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(13).m() =
            TestBodyInner::new(c"function f1() { f2(); } function f2() {}".p());
        *inners.cast::<TestBodyInner>().add(14).m() = TestBodyInner::new(c"let var1;".p());
        *inners.cast::<TestBodyInner>().add(15).m() = TestBodyInner::new(c"let var1; var1 = 5;".p());
        *inners.cast::<TestBodyInner>().add(16).m() = TestBodyInner::new(c"if (true) { let var1; }".p());
        *inners.cast::<TestBodyInner>().add(17).m() = TestBodyInner::new(c"if (true) { let var1; var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(18).m() = TestBodyInner::new(c"let var1; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(19).m() =
            TestBodyInner::new(c"let var1; var1 = 5; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(20).m() = TestBodyInner::new(c"let var1; function f() { var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(21).m() = TestBodyInner::new(c"const var1 = 5;".p());
        *inners.cast::<TestBodyInner>().add(22).m() = TestBodyInner::new(c"if (true) { const var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(23).m() = TestBodyInner::new(c"const var1 = 5; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(24).m() = TestBodyInner::new(c"function f1() { let var2; }".p());
        *inners.cast::<TestBodyInner>().add(25).m() =
            TestBodyInner::new(c"var var1 = function f1() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(26).m() =
            TestBodyInner::new(c"let var1 = function f1() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(27).m() =
            TestBodyInner::new(c"const var1 = function f1() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(28).m() = TestBodyInner::new(c"var var1 = function() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(29).m() = TestBodyInner::new(c"let var1 = function() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(30).m() = TestBodyInner::new(c"const var1 = function() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(31).m() = TestBodyInner::new(c"function *f1() { let var2; }".p());
        *inners.cast::<TestBodyInner>().add(32).m() =
            TestBodyInner::new(c"let var1 = function *f1() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(33).m() = TestBodyInner::new(c"let var1 = function*() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(34).m() = TestBodyInner::new(c"async function f1() { let var2; }".p());
        *inners.cast::<TestBodyInner>().add(35).m() =
            TestBodyInner::new(c"let var1 = async function f1() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(36).m() =
            TestBodyInner::new(c"let var1 = async function() { let var2; };".p());
        *inners.cast::<TestBodyInner>().add(37).m() = TestBodyInner::new(c"var var1; var var1;".p());
        *inners.cast::<TestBodyInner>().add(38).m() = TestBodyInner::new(c"var var1; var var1; var1 = 5;".p());
        *inners.cast::<TestBodyInner>().add(39).m() = TestBodyInner::new(c"var var1; if (true) { var var1; }".p());
        *inners.cast::<TestBodyInner>().add(40).m() = TestBodyInner::new(c"if (true) { var var1; var var1; }".p());
        *inners.cast::<TestBodyInner>().add(41).m() =
            TestBodyInner::new(c"var var1; if (true) { var var1; var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(42).m() =
            TestBodyInner::new(c"if (true) { var var1; var var1; var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(43).m() =
            TestBodyInner::new(c"var var1; var var1; function f() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(44).m() =
            TestBodyInner::new(c"var var1; var var1; function f() { var1 = 5; }".p());
        *inners.cast::<TestBodyInner>().add(45).m() = TestBodyInner::new(c"var var1; if (true) { var var1; }".p());
        *inners.cast::<TestBodyInner>().add(46).m() = TestBodyInner::new(c"var var1; if (true) { let var1; }".p());
        *inners.cast::<TestBodyInner>().add(47).m() = TestBodyInner::new(c"let var1; if (true) { let var1; }".p());
        *inners.cast::<TestBodyInner>().add(48).m() =
            TestBodyInner::new(c"var var1; if (true) { const var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(49).m() =
            TestBodyInner::new(c"const var1 = 0; if (true) { const var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(50).m() =
            TestBodyInner::new(c"if (true) { if (true) { function f() { var var1 = 5; } } }".p());
        *inners.cast::<TestBodyInner>().add(51).m() = TestBodyInner::new(c"arguments;".p());
        *inners.cast::<TestBodyInner>().add(52).m() = TestBodyInner::with_skip(c"arguments = 5;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(53).m() = TestBodyInner::new(c"if (true) { arguments; }".p());
        *inners.cast::<TestBodyInner>().add(54).m() =
            TestBodyInner::with_skip(c"if (true) { arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(55).m() = TestBodyInner::new(c"() => { arguments; };".p());
        *inners.cast::<TestBodyInner>().add(56).m() =
            TestBodyInner::with_source(c"var1, var2, var3".p(), c"arguments;".p());
        *inners.cast::<TestBodyInner>().add(57).m() =
            TestBodyInner::with_source_and_skip(c"var1, var2, var3".p(), c"arguments = 5;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(58).m() =
            TestBodyInner::with_source(c"var1, var2, var3".p(), c"() => { arguments; };".p());
        *inners.cast::<TestBodyInner>().add(59).m() =
            TestBodyInner::with_source_and_skip(c"var1, var2, var3".p(), c"() => { arguments = 5; };".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(60).m() = TestBodyInner::new(c"this;".p());
        *inners.cast::<TestBodyInner>().add(61).m() = TestBodyInner::new(c"if (true) { this; }".p());
        *inners.cast::<TestBodyInner>().add(62).m() = TestBodyInner::new(c"() => { this; };".p());
        *inners.cast::<TestBodyInner>().add(63).m() = TestBodyInner::with_skip(c"var arguments;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(64).m() =
            TestBodyInner::with_skip(c"var arguments; arguments = 5;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(65).m() = TestBodyInner::with_skip_and_precise(
            c"if (true) { var arguments; }".p(),
            SKIP_STRICT,
            PreciseMaybeAssigned::NO,
        );
        *inners.cast::<TestBodyInner>().add(66).m() =
            TestBodyInner::with_skip(c"if (true) { var arguments; arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(67).m() =
            TestBodyInner::with_skip(c"var arguments; function f() { arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(68).m() =
            TestBodyInner::with_skip(c"var arguments; arguments = 5; function f() { arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(69).m() =
            TestBodyInner::with_skip(c"var arguments; function f() { arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(70).m() = TestBodyInner::with_skip(c"let arguments;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(71).m() =
            TestBodyInner::with_skip(c"let arguments; arguments = 5;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(72).m() =
            TestBodyInner::with_skip(c"if (true) { let arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(73).m() =
            TestBodyInner::with_skip(c"if (true) { let arguments; arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(74).m() =
            TestBodyInner::with_skip(c"let arguments; function f() { arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(75).m() =
            TestBodyInner::with_skip(c"let arguments; arguments = 5; function f() { arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(76).m() =
            TestBodyInner::with_skip(c"let arguments; function f() { arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(77).m() =
            TestBodyInner::with_skip(c"const arguments = 5;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(78).m() =
            TestBodyInner::with_skip(c"if (true) { const arguments = 5; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(79).m() =
            TestBodyInner::with_skip(c"const arguments = 5; function f() { arguments; }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(80).m() = TestBodyInner::new(c"var [var1, var2] = [1, 2];".p());
        *inners.cast::<TestBodyInner>().add(81).m() =
            TestBodyInner::new(c"var [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".p());
        *inners.cast::<TestBodyInner>().add(82).m() =
            TestBodyInner::new(c"var [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".p());
        *inners.cast::<TestBodyInner>().add(83).m() = TestBodyInner::new(c"var [var1, ...var2] = [1, 2, 3];".p());
        *inners.cast::<TestBodyInner>().add(84).m() =
            TestBodyInner::new(c"var {var1: var2, var3: var4} = {var1: 1, var3: 2};".p());
        *inners.cast::<TestBodyInner>().add(85).m() =
            TestBodyInner::new(c"var {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".p());
        *inners.cast::<TestBodyInner>().add(86).m() =
            TestBodyInner::new(c"var {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".p());
        *inners.cast::<TestBodyInner>().add(87).m() = TestBodyInner::new(c"let [var1, var2] = [1, 2];".p());
        *inners.cast::<TestBodyInner>().add(88).m() =
            TestBodyInner::new(c"let [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".p());
        *inners.cast::<TestBodyInner>().add(89).m() =
            TestBodyInner::new(c"let [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".p());
        *inners.cast::<TestBodyInner>().add(90).m() = TestBodyInner::new(c"let [var1, ...var2] = [1, 2, 3];".p());
        *inners.cast::<TestBodyInner>().add(91).m() =
            TestBodyInner::new(c"let {var1: var2, var3: var4} = {var1: 1, var3: 2};".p());
        *inners.cast::<TestBodyInner>().add(92).m() =
            TestBodyInner::new(c"let {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".p());
        *inners.cast::<TestBodyInner>().add(93).m() =
            TestBodyInner::new(c"let {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".p());
        *inners.cast::<TestBodyInner>().add(94).m() = TestBodyInner::new(c"const [var1, var2] = [1, 2];".p());
        *inners.cast::<TestBodyInner>().add(95).m() =
            TestBodyInner::new(c"const [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".p());
        *inners.cast::<TestBodyInner>().add(96).m() =
            TestBodyInner::new(c"const [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".p());
        *inners.cast::<TestBodyInner>().add(97).m() = TestBodyInner::new(c"const [var1, ...var2] = [1, 2, 3];".p());
        *inners.cast::<TestBodyInner>().add(98).m() =
            TestBodyInner::new(c"const {var1: var2, var3: var4} = {var1: 1, var3: 2};".p());
        *inners.cast::<TestBodyInner>().add(99).m() =
            TestBodyInner::new(c"const {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".p());
        *inners.cast::<TestBodyInner>().add(100).m() =
            TestBodyInner::new(c"const {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".p());
        *inners.cast::<TestBodyInner>().add(101).m() =
            TestBodyInner::new(c"var [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".p());
        *inners.cast::<TestBodyInner>().add(102).m() =
            TestBodyInner::new(c"var {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".p());
        *inners.cast::<TestBodyInner>().add(103).m() =
            TestBodyInner::new(c"let [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".p());
        *inners.cast::<TestBodyInner>().add(104).m() =
            TestBodyInner::new(c"let {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".p());
        *inners.cast::<TestBodyInner>().add(105).m() =
            TestBodyInner::new(c"const [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".p());
        *inners.cast::<TestBodyInner>().add(106).m() =
            TestBodyInner::new(c"const {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".p());
        *inners.cast::<TestBodyInner>().add(107).m() = TestBodyInner::new(c"test;".p());
        *inners.cast::<TestBodyInner>().add(108).m() = TestBodyInner::new(c"function f1() { f1; }".p());
        *inners.cast::<TestBodyInner>().add(109).m() =
            TestBodyInner::new(c"function f1() { function f2() { f1; } }".p());
        *inners.cast::<TestBodyInner>().add(110).m() =
            TestBodyInner::with_skip(c"function arguments() {}".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(111).m() =
            TestBodyInner::with_skip(c"function f1() {} function f1() {}".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(112).m() = TestBodyInner::new(c"var f1; function f1() {}".p());
        *inners.cast::<TestBodyInner>().add(113).m() = TestBodyInner::new(c"test = 3;".p());
        *inners.cast::<TestBodyInner>().add(114).m() = TestBodyInner::new(c"function f1() { f1 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(115).m() = TestBodyInner::new(c"function f1() { f1; } f1 = 3;".p());
        *inners.cast::<TestBodyInner>().add(116).m() =
            TestBodyInner::with_skip(c"function arguments() {} arguments = 8;".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(117).m() =
            TestBodyInner::with_skip(c"function f1() {} f1 = 3; function f1() {}".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(118).m() = TestBodyInner::new(c"var var1; eval('');".p());
        *inners.cast::<TestBodyInner>().add(119).m() = TestBodyInner::new(c"var var1; function f1() { eval(''); }".p());
        *inners.cast::<TestBodyInner>().add(120).m() = TestBodyInner::new(c"let var1; eval('');".p());
        *inners.cast::<TestBodyInner>().add(121).m() = TestBodyInner::new(c"let var1; function f1() { eval(''); }".p());
        *inners.cast::<TestBodyInner>().add(122).m() = TestBodyInner::new(c"const var1 = 10; eval('');".p());
        *inners.cast::<TestBodyInner>().add(123).m() =
            TestBodyInner::new(c"const var1 = 10; function f1() { eval(''); }".p());
        *inners.cast::<TestBodyInner>().add(124).m() =
            TestBodyInner::new(c"for (var var1 = 0; var1 < 10; ++var1) { }".p());
        *inners.cast::<TestBodyInner>().add(125).m() =
            TestBodyInner::new(c"for (let var1 = 0; var1 < 10; ++var1) { }".p());
        *inners.cast::<TestBodyInner>().add(126).m() =
            TestBodyInner::new(c"for (const var1 = 0; var1 < 10; ++var1) { }".p());
        *inners.cast::<TestBodyInner>().add(127).m() =
            TestBodyInner::new(c"for (var var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(128).m() =
            TestBodyInner::new(c"for (let var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(129).m() =
            TestBodyInner::new(c"for (const var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(130).m() = TestBodyInner::new(c"for (var1 of [1, 2]) { }".p());
        *inners.cast::<TestBodyInner>().add(131).m() = TestBodyInner::new(c"for (var var1 of [1, 2]) { }".p());
        *inners.cast::<TestBodyInner>().add(132).m() = TestBodyInner::new(c"for (let var1 of [1, 2]) { }".p());
        *inners.cast::<TestBodyInner>().add(133).m() = TestBodyInner::new(c"for (const var1 of [1, 2]) { }".p());
        *inners.cast::<TestBodyInner>().add(134).m() = TestBodyInner::new(c"for (var1 of [1, 2]) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(135).m() = TestBodyInner::new(c"for (var var1 of [1, 2]) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(136).m() = TestBodyInner::new(c"for (let var1 of [1, 2]) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(137).m() = TestBodyInner::new(c"for (const var1 of [1, 2]) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(138).m() = TestBodyInner::new(c"for (var1 of [1, 2]) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(139).m() =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(140).m() =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(141).m() =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(142).m() =
            TestBodyInner::new(c"for (var1 of [1, 2]) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(143).m() =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(144).m() =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(145).m() =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(146).m() =
            TestBodyInner::new(c"for (var1 of [1, 2]) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(147).m() =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(148).m() =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(149).m() =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(150).m() = TestBodyInner::new(c"for (var1 in {a: 6}) { }".p());
        *inners.cast::<TestBodyInner>().add(151).m() = TestBodyInner::new(c"for (var var1 in {a: 6}) { }".p());
        *inners.cast::<TestBodyInner>().add(152).m() = TestBodyInner::new(c"for (let var1 in {a: 6}) { }".p());
        *inners.cast::<TestBodyInner>().add(153).m() = TestBodyInner::new(c"for (const var1 in {a: 6}) { }".p());
        *inners.cast::<TestBodyInner>().add(154).m() = TestBodyInner::new(c"for (var1 in {a: 6}) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(155).m() = TestBodyInner::new(c"for (var var1 in {a: 6}) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(156).m() = TestBodyInner::new(c"for (let var1 in {a: 6}) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(157).m() = TestBodyInner::new(c"for (const var1 in {a: 6}) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(158).m() = TestBodyInner::new(c"for (var1 in {a: 6}) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(159).m() =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(160).m() =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(161).m() =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { var1 = 0; }".p());
        *inners.cast::<TestBodyInner>().add(162).m() =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(163).m() =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(164).m() =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(165).m() =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(166).m() =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(167).m() =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(168).m() =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(169).m() =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(170).m() =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(171).m() =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(172).m() =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(173).m() =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(174).m() =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { }".p());
        *inners.cast::<TestBodyInner>().add(175).m() =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { }".p());
        *inners.cast::<TestBodyInner>().add(176).m() =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { }".p());
        *inners.cast::<TestBodyInner>().add(177).m() =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { }".p());
        *inners.cast::<TestBodyInner>().add(178).m() =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(179).m() =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(180).m() =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(181).m() =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(182).m() =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(183).m() =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(184).m() =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(185).m() =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(186).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(187).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(188).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var2; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(189).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1; var2; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(190).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1 = 0; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(191).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var2 = 0; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(192).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1 = 0; var2 = 0; }] of [[1]]) { }".p());
        *inners.cast::<TestBodyInner>().add(193).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(194).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2; } }".p());
        *inners.cast::<TestBodyInner>().add(195).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; var2; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(196).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(197).m() =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2 = 0; } }".p());
        *inners.cast::<TestBodyInner>().add(198).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; var2 = 0; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(199).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(200).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var2; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(201).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; var2; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(202).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(203).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var2; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(204).m() = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; var2; } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(205).m() =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 < 2; ++var1) { }".p());
        *inners.cast::<TestBodyInner>().add(206).m() =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 < 2; ++var1) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(207).m() = TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { }".p());
        *inners.cast::<TestBodyInner>().add(208).m() =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(209).m() =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1 = 6; } }".p());
        *inners.cast::<TestBodyInner>().add(210).m() =
            TestBodyInner::new(c"var var1 = 0; for(var1; var1 < 2; ++var1) { }".p());
        *inners.cast::<TestBodyInner>().add(211).m() =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 < 2; ++var1) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(212).m() =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { }".p());
        *inners.cast::<TestBodyInner>().add(213).m() =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(214).m() =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1 = 6; } }".p());
        *inners.cast::<TestBodyInner>().add(215).m() = TestBodyInner::new(c"if (true) { function f1() {} }".p());
        *inners.cast::<TestBodyInner>().add(216).m() =
            TestBodyInner::with_skip(c"if (true) { function f1() {} function f1() {} }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(217).m() =
            TestBodyInner::new(c"if (true) { if (true) { function f1() {} } }".p());
        *inners.cast::<TestBodyInner>().add(218).m() =
            TestBodyInner::with_skip(c"if (true) { if (true) { function f1() {} function f1() {} } }".p(), SKIP_STRICT);
        *inners.cast::<TestBodyInner>().add(219).m() =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(220).m() =
            TestBodyInner::new(c"if (true) { function f1() {} function foo() { f1; } }".p());
        *inners.cast::<TestBodyInner>().add(221).m() =
            TestBodyInner::new(c"if (true) { function f1() {} } function foo() { f1; }".p());
        *inners.cast::<TestBodyInner>().add(222).m() = TestBodyInner::with_skip(
            c"if (true) { function f1() {} function f1() {} function foo() { f1; } }".p(),
            SKIP_STRICT,
        );
        *inners.cast::<TestBodyInner>().add(223).m() = TestBodyInner::with_skip(
            c"if (true) { function f1() {} function f1() {} } function foo() { f1; }".p(),
            SKIP_STRICT,
        );
        *inners.cast::<TestBodyInner>().add(224).m() =
            TestBodyInner::new(c"if (true) { if (true) { function f1() {} } function foo() { f1; } }".p());
        *inners.cast::<TestBodyInner>().add(225).m() = TestBodyInner::with_skip(
            c"if (true) { if (true) { function f1() {} function f1() {} } function foo() { f1; } }".p(),
            SKIP_STRICT,
        );
        *inners.cast::<TestBodyInner>().add(226).m() =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; function foo() { f1; } }".p());
        *inners.cast::<TestBodyInner>().add(227).m() =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; } function foo() { f1; }".p());
        *inners.cast::<TestBodyInner>().add(228).m() =
            TestBodyInner::new(c"var f1 = 1; if (true) { function f1() {} }".p());
        *inners.cast::<TestBodyInner>().add(229).m() =
            TestBodyInner::new(c"var f1 = 1; if (true) { function f1() {} } function foo() { f1; }".p());
        *inners.cast::<TestBodyInner>().add(230).m() =
            TestBodyInner::new(c"if (true) { function f1() {} function f2() { f1(); } }".p());
        *inners.cast::<TestBodyInner>().add(231).m() = TestBodyInner::new(c"if (true) { function *f1() {} }".p());
        *inners.cast::<TestBodyInner>().add(232).m() = TestBodyInner::new(c"if (true) { async function f1() {} }".p());
        *inners.cast::<TestBodyInner>().add(233).m() =
            TestBodyInner::new(c"try { } catch(var1) { if (true) { function var1() {} } }".p());
        *inners.cast::<TestBodyInner>().add(234).m() =
            TestBodyInner::with_source(c"var1".p(), Ptr::new(rt::EMPTY.as_ptr()));
        *inners.cast::<TestBodyInner>().add(235).m() = TestBodyInner::with_source(c"var1".p(), c"var1;".p());
        *inners.cast::<TestBodyInner>().add(236).m() = TestBodyInner::with_source(c"var1".p(), c"var1 = 9;".p());
        *inners.cast::<TestBodyInner>().add(237).m() =
            TestBodyInner::with_source(c"var1".p(), c"function f1() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(238).m() =
            TestBodyInner::with_source(c"var1".p(), c"function f1() { var1 = 9; }".p());
        *inners.cast::<TestBodyInner>().add(239).m() =
            TestBodyInner::with_source(c"var1, var2".p(), Ptr::new(rt::EMPTY.as_ptr()));
        *inners.cast::<TestBodyInner>().add(240).m() = TestBodyInner::with_source(c"var1, var2".p(), c"var2;".p());
        *inners.cast::<TestBodyInner>().add(241).m() = TestBodyInner::with_source(c"var1, var2".p(), c"var2 = 9;".p());
        *inners.cast::<TestBodyInner>().add(242).m() =
            TestBodyInner::with_source(c"var1, var2".p(), c"function f1() { var2; }".p());
        *inners.cast::<TestBodyInner>().add(243).m() =
            TestBodyInner::with_source(c"var1, var2".p(), c"function f1() { var2 = 9; }".p());
        *inners.cast::<TestBodyInner>().add(244).m() = TestBodyInner::with_source(c"var1, var2".p(), c"var1;".p());
        *inners.cast::<TestBodyInner>().add(245).m() = TestBodyInner::with_source(c"var1, var2".p(), c"var1 = 9;".p());
        *inners.cast::<TestBodyInner>().add(246).m() =
            TestBodyInner::with_source(c"var1, var2".p(), c"function f1() { var1; }".p());
        *inners.cast::<TestBodyInner>().add(247).m() =
            TestBodyInner::with_source(c"var1, var2".p(), c"function f1() { var1 = 9; }".p());
        *inners.cast::<TestBodyInner>().add(248).m() = TestBodyInner::with_source_and_skip(
            c"var1, var1".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT | SKIP_ARROW,
        );
        *inners.cast::<TestBodyInner>().add(249).m() =
            TestBodyInner::with_source_and_skip(c"var1, var1".p(), c"var1;".p(), SKIP_STRICT | SKIP_ARROW);
        *inners.cast::<TestBodyInner>().add(250).m() =
            TestBodyInner::with_source_and_skip(c"var1, var1".p(), c"var1 = 9;".p(), SKIP_STRICT | SKIP_ARROW);
        *inners.cast::<TestBodyInner>().add(251).m() = TestBodyInner::with_source_and_skip(
            c"var1, var1".p(),
            c"function f1() { var1; }".p(),
            SKIP_STRICT | SKIP_ARROW,
        );
        *inners.cast::<TestBodyInner>().add(252).m() = TestBodyInner::with_source_and_skip(
            c"var1, var1".p(),
            c"function f1() { var1 = 9; }".p(),
            SKIP_STRICT | SKIP_ARROW,
        );
        *inners.cast::<TestBodyInner>().add(253).m() =
            TestBodyInner::with_source_and_skip(c"...var2".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(254).m() =
            TestBodyInner::with_source_and_skip(c"...var2".p(), c"var2;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(255).m() =
            TestBodyInner::with_source_and_skip(c"...var2".p(), c"var2 = 9;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(256).m() =
            TestBodyInner::with_source_and_skip(c"...var2".p(), c"function f1() { var2; }".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(257).m() = TestBodyInner::with_source_and_skip(
            c"...var2".p(),
            c"function f1() { var2 = 9; }".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(258).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...var2".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(259).m() =
            TestBodyInner::with_source_and_skip(c"var1, ...var2".p(), c"var2;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(260).m() =
            TestBodyInner::with_source_and_skip(c"var1, ...var2".p(), c"var2 = 9;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(261).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...var2".p(),
            c"function f1() { var2; }".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(262).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...var2".p(),
            c"function f1() { var2 = 9; }".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(263).m() =
            TestBodyInner::with_source_and_skip(c"var1 = 3".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(264).m() = TestBodyInner::with_source_and_skip(
            c"var1, var2 = var1".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(265).m() = TestBodyInner::with_source_and_skip(
            c"var1, var2 = 4, ...var3".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(266).m() =
            TestBodyInner::with_source_and_skip(c"[]".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(267).m() =
            TestBodyInner::with_source_and_skip(c"{}".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(268).m() =
            TestBodyInner::with_source_and_skip(c"[var1]".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(269).m() = TestBodyInner::with_source_and_skip(
            c"{name1: var1}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(270).m() =
            TestBodyInner::with_source_and_skip(c"{var1}".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(271).m() =
            TestBodyInner::with_source_and_skip(c"[var1]".p(), c"var1;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(272).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"var1;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(273).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"name1;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(274).m() =
            TestBodyInner::with_source_and_skip(c"{var1}".p(), c"var1;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(275).m() =
            TestBodyInner::with_source_and_skip(c"[var1]".p(), c"var1 = 16;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(276).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"var1 = 16;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(277).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"name1 = 16;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(278).m() =
            TestBodyInner::with_source_and_skip(c"{var1}".p(), c"var1 = 16;".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(279).m() =
            TestBodyInner::with_source_and_skip(c"[var1]".p(), c"() => { var1; };".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(280).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"() => { var1; };".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(281).m() =
            TestBodyInner::with_source_and_skip(c"{name1: var1}".p(), c"() => { name1; };".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(282).m() =
            TestBodyInner::with_source_and_skip(c"{var1}".p(), c"() => { var1; };".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(283).m() = TestBodyInner::with_source_and_skip(
            c"[var1, var2, var3]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(284).m() = TestBodyInner::with_source_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(285).m() = TestBodyInner::with_source_and_skip(
            c"{var1, var2, var3}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(286).m() = TestBodyInner::with_source_and_skip(
            c"[var1, var2, var3]".p(),
            c"() => { var2 = 16;};".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(287).m() = TestBodyInner::with_source_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".p(),
            c"() => { var2 = 16;};".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(288).m() = TestBodyInner::with_source_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".p(),
            c"() => { name2 = 16;};".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(289).m() = TestBodyInner::with_source_and_skip(
            c"{var1, var2, var3}".p(),
            c"() => { var2 = 16;};".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(290).m() = TestBodyInner::with_source_and_skip(
            c"[var1, [var2, var3], {var4, name5: [var5, var6]}]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(291).m() = TestBodyInner::with_source_and_skip(c"var1, [var2], var3 = 24, [var4, var5] = [2, 4], var6, {var7}, var8, {name9: var9, name10: var10}, ...var11".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(292).m() = TestBodyInner::with_source_and_skip(
            c"var1 = {} = {}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(293).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...[var2]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(294).m() =
            TestBodyInner::with_source_and_skip(c"var1, ...[var2]".p(), c"() => { var2; };".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(295).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...{0: var2}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(296).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...{0: var2}".p(),
            c"() => { var2; };".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(297).m() =
            TestBodyInner::with_source_and_skip(c"var1, ...[]".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(298).m() =
            TestBodyInner::with_source_and_skip(c"var1, ...{}".p(), Ptr::new(rt::EMPTY.as_ptr()), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(299).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...[var2, var3]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(300).m() = TestBodyInner::with_source_and_skip(
            c"var1, ...{0: var2, 1: var3}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(301).m() = TestBodyInner::with_source_and_skip(
            c"[var1, var2] = [2, 4]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(302).m() = TestBodyInner::with_source_and_skip(
            c"{var1, var2} = {var1: 3, var2: 3}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(303).m() = TestBodyInner::with_source_and_skip(
            c"[var1 = 4, var2 = var1]".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(304).m() = TestBodyInner::with_source_and_skip(
            c"{var1 = 4, var2 = var1}".p(),
            Ptr::new(rt::EMPTY.as_ptr()),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(305).m() =
            TestBodyInner::with_source(c"var1, var2".p(), c"var var1 = 16; () => { var1 = 17; };".p());
        *inners.cast::<TestBodyInner>().add(306).m() = TestBodyInner::with_source_and_skip(
            c"[var1, var2]".p(),
            c"var var1 = 16; () => { var1 = 17; };".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(307).m() = TestBodyInner::with_source_and_skip(
            c"{var1, var2}".p(),
            c"var var1 = 16; () => { var1 = 17; };".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(308).m() = TestBodyInner::with_source_and_skip(
            c"var1, var2, ...var3".p(),
            c"var var3 = 16; () => { var3 = 17; };".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(309).m() = TestBodyInner::with_source_and_skip(
            c"var1, var2 = var1".p(),
            c"var var1 = 16; () => { var1 = 17; };".p(),
            SKIP_STRICT_FUNCTION,
        );
        *inners.cast::<TestBodyInner>().add(310).m() = TestBodyInner::with_source_and_skip_and_precise(
            c"var1, var2".p(),
            c"for (;;) { function var1() { } }".p(),
            DONT_SKIP,
            PreciseMaybeAssigned::NO,
        );
        *inners.cast::<TestBodyInner>().add(311).m() = TestBodyInner::with_source_and_skip_and_precise(
            c"var1, var2 = eval(''), var3".p(),
            c"let var4 = 0;".p(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *inners.cast::<TestBodyInner>().add(312).m() = TestBodyInner::with_source_and_skip_and_precise(
            c"var1, var2 = eval(''), var3 = eval('')".p(),
            c"let var4 = 0;".p(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *inners.cast::<TestBodyInner>().add(313).m() = TestBodyInner::with_source_and_skip_and_precise(
            c"var1, var2 = (var3, var4 = eval(''), var5) => { let var6; }, var7".p(),
            c"let var8 = 0;".p(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *inners.cast::<TestBodyInner>().add(314).m() =
            TestBodyInner::with_source_and_skip(c"var1 = 1, var2 = 2".p(), c"eval('');".p(), SKIP_STRICT_FUNCTION);
        *inners.cast::<TestBodyInner>().add(315).m() = TestBodyInner::new(c"try { } catch(var1) { }".p());
        *inners.cast::<TestBodyInner>().add(316).m() = TestBodyInner::new(c"try { } catch(var1) { var1; }".p());
        *inners.cast::<TestBodyInner>().add(317).m() = TestBodyInner::new(c"try { } catch(var1) { var1 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(318).m() =
            TestBodyInner::new(c"try { } catch(var1) { function f() { var1; } }".p());
        *inners.cast::<TestBodyInner>().add(319).m() =
            TestBodyInner::new(c"try { } catch(var1) { function f() { var1 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(320).m() =
            TestBodyInner::new(c"try { } catch({var1, var2}) { function f() { var1 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(321).m() =
            TestBodyInner::new(c"try { } catch([var1, var2]) { function f() { var1 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(322).m() =
            TestBodyInner::new(c"try { } catch({var1 = 1, var2: var3 = 2}) { function f() { var1; var3; } }".p());
        *inners.cast::<TestBodyInner>().add(323).m() =
            TestBodyInner::new(c"try { } catch([var1 = 1, var2 = 2]) { function f() { var1; var2; } }".p());
        *inners.cast::<TestBodyInner>().add(324).m() = TestBodyInner::new(c"try { } catch({}) { }".p());
        *inners.cast::<TestBodyInner>().add(325).m() = TestBodyInner::new(c"try { } catch([]) { }".p());
        *inners.cast::<TestBodyInner>().add(326).m() = TestBodyInner::new(c"try { } catch(var1) { var var1 = 3; }".p());
        *inners.cast::<TestBodyInner>().add(327).m() =
            TestBodyInner::new(c"try { } catch(var1) { var var1 = 3; function f() { var1 = 3; } }".p());
        *inners.cast::<TestBodyInner>().add(328).m() = TestBodyInner::new(c"class MyClass {}".p());
        *inners.cast::<TestBodyInner>().add(329).m() = TestBodyInner::new(c"var1 = class MyClass {};".p());
        *inners.cast::<TestBodyInner>().add(330).m() = TestBodyInner::new(c"var var1 = class MyClass {};".p());
        *inners.cast::<TestBodyInner>().add(331).m() = TestBodyInner::new(c"let var1 = class MyClass {};".p());
        *inners.cast::<TestBodyInner>().add(332).m() = TestBodyInner::new(c"const var1 = class MyClass {};".p());
        *inners.cast::<TestBodyInner>().add(333).m() = TestBodyInner::new(c"var var1 = class {};".p());
        *inners.cast::<TestBodyInner>().add(334).m() = TestBodyInner::new(c"let var1 = class {};".p());
        *inners.cast::<TestBodyInner>().add(335).m() = TestBodyInner::new(c"const var1 = class {};".p());
        *inners.cast::<TestBodyInner>().add(336).m() = TestBodyInner::new(c"class MyClass { constructor() {} }".p());
        *inners.cast::<TestBodyInner>().add(337).m() =
            TestBodyInner::new(c"class MyClass { constructor() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(338).m() =
            TestBodyInner::new(c"class MyClass { constructor() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(339).m() =
            TestBodyInner::new(c"class MyClass { constructor() { var var1; function foo() { var1 = 11; } } }".p());
        *inners.cast::<TestBodyInner>().add(340).m() = TestBodyInner::new(c"class MyClass { m() {} }".p());
        *inners.cast::<TestBodyInner>().add(341).m() = TestBodyInner::new(c"class MyClass { m() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(342).m() =
            TestBodyInner::new(c"class MyClass { m() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(343).m() =
            TestBodyInner::new(c"class MyClass { m() { var var1; function foo() { var1 = 11; } } }".p());
        *inners.cast::<TestBodyInner>().add(344).m() = TestBodyInner::new(c"class MyClass { static m() {} }".p());
        *inners.cast::<TestBodyInner>().add(345).m() =
            TestBodyInner::new(c"class MyClass { static m() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(346).m() =
            TestBodyInner::new(c"class MyClass { static m() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(347).m() =
            TestBodyInner::new(c"class MyClass { static m() { var var1; function foo() { var1 = 11; } } }".p());
        *inners.cast::<TestBodyInner>().add(348).m() =
            TestBodyInner::new(c"class MyBase {} class MyClass extends MyBase {}".p());
        *inners.cast::<TestBodyInner>().add(349).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() {} }".p());
        *inners.cast::<TestBodyInner>().add(350).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { super(); } }".p());
        *inners.cast::<TestBodyInner>().add(351).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(352).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(353).m() = TestBodyInner::new(
            c"class MyClass extends MyBase { constructor() { var var1; function foo() { var1 = 11; } } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(354).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { m() {} }".p());
        *inners.cast::<TestBodyInner>().add(355).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { super.foo; } }".p());
        *inners.cast::<TestBodyInner>().add(356).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(357).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(358).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { var var1; function foo() { var1 = 11; } } }".p());
        *inners.cast::<TestBodyInner>().add(359).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() {} }".p());
        *inners.cast::<TestBodyInner>().add(360).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { super.foo; } }".p());
        *inners.cast::<TestBodyInner>().add(361).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { var var1; } }".p());
        *inners.cast::<TestBodyInner>().add(362).m() =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { var var1 = 11; } }".p());
        *inners.cast::<TestBodyInner>().add(363).m() = TestBodyInner::new(
            c"class MyClass extends MyBase { static m() { var var1; function foo() { var1 = 11; } } }".p(),
        );
        *inners.cast::<TestBodyInner>().add(364).m() = TestBodyInner::new(c"class X { ['bar'] = 1; }; new X;".p());
        *inners.cast::<TestBodyInner>().add(365).m() =
            TestBodyInner::new(c"class X { static ['foo'] = 2; }; new X;".p());
        *inners.cast::<TestBodyInner>().add(366).m() =
            TestBodyInner::new(c"class X { ['bar'] = 1; static ['foo'] = 2; }; new X;".p());
        *inners.cast::<TestBodyInner>().add(367).m() = TestBodyInner::new(c"class X { #x = 1 }; new X;".p());
        *inners.cast::<TestBodyInner>().add(368).m() =
            TestBodyInner::new(c"function t() { return class { #x = 1 }; } new t();".p());
        let _inners = rt::guard(inners);
        let mut i: u32 = 0;
        while (i as usize) < arraysize!(outers) {
            let outer = *outers.p().cast::<TestBodyOuter>().offset(i as isize);
            let mut j: u32 = 0;
            while (j as usize) < rt::len(inners) {
                'next: {
                    rt::scoped!(
                        TestBodyInner,
                        inner = TestBodyInner::new_copy(inners.cast::<TestBodyInner>().offset(j as isize))
                    );
                    if outer.strict_outer && (inner.skip & SKIP_STRICT_OUTER) as i32 != 0 {
                        break 'next;
                    }
                    if outer.strict_test_function && (inner.skip & SKIP_STRICT_FUNCTION) as i32 != 0 {
                        break 'next;
                    }
                    if outer.arrow && (inner.skip & SKIP_ARROW) as i32 != 0 {
                        break 'next;
                    }
                    let code = outer.code;
                    let code_len = utf8_length_helper(code);
                    let params_len = utf8_length_helper(inner.params);
                    let source_len = utf8_length_helper(inner.source);
                    let len = code_len.wrapping_add(params_len).wrapping_add(source_len);
                    rt::object!(mut program = UniqueArray::<i8>::new_for_overwrite(len.wrapping_add(1) as usize));
                    snprintf(program.as_span(), code, rt::va!(inner.params, inner.source));
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
                    let source = <DirectHandle<String>>::from_handle(
                        factory.internalize_utf8_string(string_view::from_value(program.begin())),
                    );
                    source.print_on(*stdout.p());
                    rt::printf(c"\n".p(), rt::va!());
                    // Compile and run the script to get a pointer to the lazy function.
                    let v = Ptr::to(&mut TestWithIsolate::try_run_js(self, program.begin())).to_local_checked();
                    let o = Utils::open_direct_handle_data(v.deref().cast());
                    let f = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(o);
                    let shared = <DirectHandle<SharedFunctionInfo>>::with_object(f.shared(), isolate);
                    check!(
                        shared.has_uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate)),
                        c"shared->HasUncompiledDataWithPreparseData(isolate)"
                    );
                    let produced_data_on_heap = Handle_2::with_object(
                        shared
                            .uncompiled_data_with_preparse_data(IsolateForSandbox::from_isolate(isolate))
                            .preparse_data(),
                        isolate,
                    );
                    let flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared.deref());
                    flags.set_is_lazy_compile(true);
                    // Parse the lazy function using the scope data.
                    rt::scoped!(UnoptimizedCompileState, using_scope_state = UnoptimizedCompileState::new());
                    rt::object!(
                        using_scope_data = ParseInfo::construct(isolate, flags, using_scope_state.p(), reusable_state)
                    );
                    using_scope_data
                        .set_consumed_preparse_data(ConsumedPreparseData::for_(isolate, produced_data_on_heap));
                    check!(parse_function(using_scope_data, shared, isolate, ReportStatisticsMode::new(true)), c"i::parsing::ParseFunction(&using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we skipped at least one function inside that scope.
                    let scope_with_skipped_functions = using_scope_data.literal().scope();
                    check!(
                        ScopeTestHelper::has_skipped_function_inside(scope_with_skipped_functions.cast()),
                        c"i::ScopeTestHelper::HasSkippedFunctionInside( scope_with_skipped_functions)"
                    );
                    // Parse the lazy function again eagerly to produce baseline data.
                    rt::scoped!(UnoptimizedCompileState, not_using_scope_state = UnoptimizedCompileState::new());
                    rt::object!(
                        not_using_scope_data =
                            ParseInfo::construct(isolate, flags, not_using_scope_state.p(), reusable_state)
                    );
                    check!(parse_function(not_using_scope_data, shared, isolate, ReportStatisticsMode::new(true)), c"i::parsing::ParseFunction(&not_using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we didn't skip anything (there's no preparsed scope data,
                    // so we cannot skip).
                    let scope_without_skipped_functions = not_using_scope_data.literal().scope();
                    check!(
                        !ScopeTestHelper::has_skipped_function_inside(scope_without_skipped_functions.cast()),
                        c"!i::ScopeTestHelper::HasSkippedFunctionInside( scope_without_skipped_functions)"
                    );
                    // Verify that scope allocation gave the same results when parsing w/ the
                    // scope data (and skipping functions), and when parsing without.
                    ScopeTestHelper::compare_scopes(
                        scope_without_skipped_functions.cast(),
                        scope_with_skipped_functions.cast(),
                        matches!(inner.precise_maybe_assigned, PreciseMaybeAssigned::YES),
                    );
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_pre_parser_scope_analysis_test_test_info() {
    *PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"PreParserScopeAnalysis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/preparser-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_pre_parser_test(), SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 63), SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPreParserTestPreParserScopeAnalysisTest>(TestFactoryImpl::<PreParserTestPreParserScopeAnalysisTest>::new_pre_parser_test_pre_parser_scope_analysis_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyOuter {
    pub code: Ptr<i8>,
    pub strict_outer: bool,
    pub strict_test_function: bool,
    pub arrow: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyInner {
    pub params: Ptr<i8>,
    pub source: Ptr<i8>,
    pub skip: SkipTests,
    pub precise_maybe_assigned: PreciseMaybeAssigned,
    pub prologue: function_6,
    pub epilogue: function_6,
}

impl TestBodyInner {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            params: other.params,
            source: other.source,
            skip: other.skip,
            precise_maybe_assigned: other.precise_maybe_assigned,
            prologue: function_6::new_copy(other.prologue.p()),
            epilogue: function_6::new_copy(other.epilogue.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.epilogue.destroy();
        self.prologue.destroy();
    }

    /// NOLINT
    #[inline]
    pub unsafe fn new(s: Ptr<i8>) -> Self {
        Self {
            params: Ptr::new(rt::EMPTY.as_ptr()),
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn with_skip(s: Ptr<i8>, skip: SkipTests) -> Self {
        Self {
            params: Ptr::new(rt::EMPTY.as_ptr()),
            source: s,
            skip,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn with_skip_and_precise(s: Ptr<i8>, skip: SkipTests, precise: PreciseMaybeAssigned) -> Self {
        Self {
            params: Ptr::new(rt::EMPTY.as_ptr()),
            source: s,
            skip,
            precise_maybe_assigned: precise,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn with_source(p: Ptr<i8>, s: Ptr<i8>) -> Self {
        Self {
            params: p,
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn with_source_and_skip(p: Ptr<i8>, s: Ptr<i8>, skip: SkipTests) -> Self {
        Self {
            params: p,
            source: s,
            skip,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }

    #[inline]
    pub unsafe fn with_source_and_skip_and_precise(
        p: Ptr<i8>,
        s: Ptr<i8>,
        skip: SkipTests,
        precise: PreciseMaybeAssigned,
    ) -> Self {
        Self {
            params: p,
            source: s,
            skip,
            precise_maybe_assigned: precise,
            prologue: function_6::from_ptrrtcvoid(Ptr::null()),
            epilogue: function_6::from_ptrrtcvoid(Ptr::null()),
        }
    }
}

impl rt::Destroy for TestBodyInner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyInner) { TestBodyInner::destroy(&*this) }
}

impl PreParserTestPreParserScopeAnalysisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestPreParserScopeAnalysisTestVtable {
    pub destroy: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest),
    pub delete: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest),
    pub set_up: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest),
    pub tear_down: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest),
    pub test_body: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest),
    pub setup: unsafe fn(*mut PreParserTestPreParserScopeAnalysisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_VTABLE: rt::Const<(
    rt::VTable<PreParserTestPreParserScopeAnalysisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestPreParserScopeAnalysisTestVtable {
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

/// Regression test for
/// https://bugs.chromium.org/p/chromium/issues/detail?id=753896. Should not
/// crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestRegress753896Test {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestRegress753896Test, base: PreParserTest);

impl PreParserTestRegress753896Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = <DirectHandle<String>>::from_handle(
            factory
                .internalize_utf8_string(string_view::of(c"function lazy() { let v = 0; if (true) { var v = 0; } }")),
        );
        let script = <DirectHandle<Script>>::from_handle(
            factory.new_script(DirectHandleString::from_direct_handle(source), ScriptEventType::Create),
        );
        rt::scoped!(UnoptimizedCompileState, state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        let flags = UnoptimizedCompileFlags::for_script_compile(isolate, script.deref());
        rt::object!(info = ParseInfo::construct(isolate, flags, state.p(), reusable_state));
        // We don't assert that parsing succeeded or that it failed; currently the
        // error is not detected inside lazy functions, but it might be in the future.
        parse_program(info, script, isolate, ReportStatisticsMode::new(true));
    }
}

pub static PRE_PARSER_TEST_REGRESS753896_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_regress753896_test_test_info() {
    *PRE_PARSER_TEST_REGRESS753896_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress753896".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/preparser-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    778,
                ))
                .0,
            ),
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".p(),
                778,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".p(),
                778,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPreParserTestRegress753896Test>(
                    TestFactoryImpl::<PreParserTestRegress753896Test>::new_pre_parser_test_regress753896_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PreParserTestRegress753896Test {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(PRE_PARSER_TEST_REGRESS753896_TEST_VTABLE));
        // Regression test for
        // https://bugs.chromium.org/p/chromium/issues/detail?id=753896. Should not
        // crash.
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestRegress753896TestVtable {
    pub destroy: unsafe fn(*mut PreParserTestRegress753896Test),
    pub delete: unsafe fn(*mut PreParserTestRegress753896Test),
    pub set_up: unsafe fn(*mut PreParserTestRegress753896Test),
    pub tear_down: unsafe fn(*mut PreParserTestRegress753896Test),
    pub test_body: unsafe fn(*mut PreParserTestRegress753896Test),
    pub setup: unsafe fn(*mut PreParserTestRegress753896Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_REGRESS753896_TEST_VTABLE: rt::Const<(rt::VTable<PreParserTestRegress753896TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PreParserTestRegress753896TestVtable {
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
pub struct PreParserTestTopLevelArrowFunctionsTest {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestTopLevelArrowFunctionsTest, base: PreParserTest);

impl PreParserTestTopLevelArrowFunctionsTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        Ptr::to(&mut TestWithIsolate::try_run_js(self, TEST_BODY_SOURCE.p().cast())).to_local_checked();
        let is_compiled = move |name: Ptr<i8>| -> bool {
            let v = Ptr::to(&mut TestWithIsolate::try_run_js(self, name)).to_local_checked();
            let o = Utils::open_direct_handle_data(v.deref().cast());
            let f = cast::<JSFunction, Object, _, DirectHandle<JSFunction>>(o);
            let shared = <DirectHandle<SharedFunctionInfo>>::with_object(f.shared(), isolate);
            shared.is_compiled()
        };
        expect_false!(
            is_compiled(c"a".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"a\")",
            821
        );
        expect_true!(
            is_compiled(c"b".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"b\")",
            822
        );
        expect_false!(
            is_compiled(c"c".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"c\")",
            823
        );
        expect_true!(
            is_compiled(c"d".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"d\")",
            824
        );
        expect_false!(
            is_compiled(c"e".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"e\")",
            825
        );
        expect_true!(
            is_compiled(c"f".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"f\")",
            826
        );
        expect_false!(
            is_compiled(c"g".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"g\")",
            827
        );
        expect_true!(
            is_compiled(c"h".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"h\")",
            828
        );
        expect_false!(
            is_compiled(c"i".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"i\")",
            829
        );
        expect_true!(
            is_compiled(c"g()".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"g()\")",
            830
        );
        expect_false!(
            is_compiled(c"h()".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"h()\")",
            831
        );
        expect_false_2!(
            is_compiled(c"i()".p()),
            c"../../test/unittests/parser/preparser-unittest.cc",
            c"IsCompiled(\"i()\")",
            832
        );
    }
}

pub static PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_top_level_arrow_functions_test_test_info() {
    *PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"TopLevelArrowFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/preparser-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 798)).0), get_type_id_pre_parser_test(), SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 798), SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 798), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPreParserTestTopLevelArrowFunctionsTest>(TestFactoryImpl::<PreParserTestTopLevelArrowFunctionsTest>::new_pre_parser_test_top_level_arrow_functions_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 411]> = rt::Const::new(rt::chars(b"\n    var a = () => { return 4; };\n    var b = (() => { return 4; });\n    var c = x => x + 2;\n    var d = (x => x + 2);\n    var e = (x, y, z) => x + y + z;\n    var f = ((x, y, z) => x + y + z);\n    // Functions declared within default parameters are also top-level.\n    var g = (x = (y => y * 2)) => { return x; };\n    var h = ((x = y => y * 2) => { return x; });\n    var i = (x = (y) => 0) => { return x; };\n  "));

impl PreParserTestTopLevelArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestTopLevelArrowFunctionsTestVtable {
    pub destroy: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest),
    pub delete: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest),
    pub set_up: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest),
    pub tear_down: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest),
    pub test_body: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest),
    pub setup: unsafe fn(*mut PreParserTestTopLevelArrowFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<PreParserTestTopLevelArrowFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestTopLevelArrowFunctionsTestVtable {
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
pub struct PreParserTestProducingAndConsumingByteDataTest {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestProducingAndConsumingByteDataTest, base: PreParserTest);

impl PreParserTestProducingAndConsumingByteDataTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(zone = Zone::construct(isolate.allocator(), c"TestBody".p()));
        rt::scoped!(vector<u8, allocator<u8>>, buffer = vector::<u8, allocator<u8>>::new());
        let bytes = PreparseDataBuilderByteData::new();
        bytes.start(buffer.p());
        bytes.reserve(32);
        bytes.reserve(32);
        check_eq_3!(buffer.size(), 32, c"buffer.size() == 32");
        let buffer_size: i32 = 64;
        bytes.reserve(buffer_size as usize);
        check_eq_3!(buffer.size(), buffer_size, c"buffer.size() == kBufferSize");
        bytes.write_varint32(1983);
        bytes.write_varint32(2147483647);
        bytes.write_uint8(4);
        bytes.write_uint8(255);
        bytes.write_varint32(0);
        bytes.write_uint8(0);
        bytes.write_uint8(100);
        // Write quarter bytes between uint8s and uint32s to verify they're stored
        // correctly.
        bytes.write_quarter(3);
        bytes.write_quarter(0);
        bytes.write_quarter(2);
        bytes.write_quarter(1);
        bytes.write_quarter(0);
        bytes.write_uint8(50);
        bytes.write_quarter(0);
        bytes.write_quarter(1);
        bytes.write_quarter(2);
        bytes.write_quarter(3);
        bytes.write_varint32(50);
        // End with a lonely quarter.
        bytes.write_quarter(0);
        bytes.write_quarter(1);
        bytes.write_quarter(2);
        bytes.write_varint32(0xff);
        // End with a lonely quarter.
        bytes.write_quarter(2);
        check_eq_3!(buffer.size(), 64, c"buffer.size() == 64");
        let data_size: i32 = 21;
        check_eq!(bytes.length(), data_size, c"bytes.length() == kDataSize");
        check_eq_3!(buffer.size(), buffer_size, c"buffer.size() == kBufferSize");
        // Copy buffer for sanity checks later-on.
        rt::scoped!(vector<u8, allocator<u8>>, copied_buffer = vector::new_copy(buffer.p()));
        // Move the data from the temporary buffer into the zone for later
        // serialization.
        bytes.finalize(zone);
        check_eq_3!(buffer.size(), 0, c"buffer.size() == 0");
        check_eq_3!(copied_buffer.size(), buffer_size, c"copied_buffer.size() == kBufferSize");
        // Serialize as a ZoneConsumedPreparseData, and read back data.
        let data_in_zone = bytes.copy_to_zone(zone, 0);
        let mut bytes_for_reading = BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::new();
        let wrapper = ZoneVectorWrapper::with_data(data_in_zone.byte_data());
        ReadingScope::with_consumed_data(bytes_for_reading.p(), wrapper);
        check_eq!(wrapper.data_length(), data_size, c"wrapper->data_length() == kDataSize");
        for i in 0..data_size {
            check_eq!(*copied_buffer.at_mut(i as usize), wrapper.get(i), c"copied_buffer.at(i) == wrapper->get(i)");
        }
        check_eq!(bytes_for_reading.read_varint32(), 1983, c"bytes_for_reading.ReadVarint32() == 1983");
        check_eq!(bytes_for_reading.read_varint32(), i32::MAX, c"bytes_for_reading.ReadVarint32() == 2147483647");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 4);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 255);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 255");
        check_eq!(bytes_for_reading.read_varint32(), 0, c"bytes_for_reading.ReadVarint32() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 100);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 3);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 50);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 3);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        check_eq!(bytes_for_reading.read_varint32(), 50, c"bytes_for_reading.ReadVarint32() == 50");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        check_eq!(bytes_for_reading.read_varint32(), 0xff, c"bytes_for_reading.ReadVarint32() == 0xff");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        check!(!bytes_for_reading.has_remaining_bytes(1), c"!bytes_for_reading.HasRemainingBytes(1)");
        // Serialize as an OnHeapConsumedPreparseData, and read back data.
        let data_on_heap = <DirectHandle<PreparseData>>::from_handle(bytes.copy_to_heap(isolate, 0));
        check_eq!(data_on_heap.data_length(), data_size, c"data_on_heap->data_length() == kDataSize");
        check_eq!(data_on_heap.children_length(), 0, c"data_on_heap->children_length() == 0");
        let mut bytes_for_reading = BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::new();
        ReadingScope::with_consumed_data(bytes_for_reading.p(), data_on_heap.deref());
        for i in 0..data_size {
            check_eq!(
                *copied_buffer.index_mut(i as usize),
                data_on_heap.get(i),
                c"copied_buffer[i] == data_on_heap->get(i)"
            );
        }
        check_eq!(bytes_for_reading.read_varint32(), 1983, c"bytes_for_reading.ReadVarint32() == 1983");
        check_eq!(bytes_for_reading.read_varint32(), i32::MAX, c"bytes_for_reading.ReadVarint32() == 2147483647");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 4);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 255);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 255");
        check_eq!(bytes_for_reading.read_varint32(), 0, c"bytes_for_reading.ReadVarint32() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 100);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 3);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_uint8(), 50);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 3);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        check_eq!(bytes_for_reading.read_varint32(), 50, c"bytes_for_reading.ReadVarint32() == 50");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 0);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 1);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        check_eq!(bytes_for_reading.read_varint32(), 0xff, c"bytes_for_reading.ReadVarint32() == 0xff");
        let _cmp = cmp_eq_impl_u8_3(bytes_for_reading.read_quarter(), 2);
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        check!(!bytes_for_reading.has_remaining_bytes(1), c"!bytes_for_reading.HasRemainingBytes(1)");
    }
}

pub static PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_producing_and_consuming_byte_data_test_test_info() {
    *PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProducingAndConsumingByteData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/preparser-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 835)).0), get_type_id_pre_parser_test(), SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 835), SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 835), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPreParserTestProducingAndConsumingByteDataTest>(TestFactoryImpl::<PreParserTestProducingAndConsumingByteDataTest>::new_pre_parser_test_producing_and_consuming_byte_data_test())).0).release().cast())
    };
}

impl PreParserTestProducingAndConsumingByteDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestProducingAndConsumingByteDataTestVtable {
    pub destroy: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest),
    pub delete: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest),
    pub set_up: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest),
    pub tear_down: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest),
    pub test_body: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest),
    pub setup: unsafe fn(*mut PreParserTestProducingAndConsumingByteDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<PreParserTestProducingAndConsumingByteDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestProducingAndConsumingByteDataTestVtable {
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
pub struct PreParserTestDefaultExpressionIsNotThisTest {
    pub base: PreParserTest,
}

rt::derives!(PreParserTestDefaultExpressionIsNotThisTest, base: PreParserTest);

impl PreParserTestDefaultExpressionIsNotThisTest {
    pub unsafe fn test_body(&self) {
        check!(!PreParserExpression::default().is_this(), c"!PreParserExpression::Default().IsThis()");
        check!(PreParserExpression::this_().is_this(), c"PreParserExpression::This().IsThis()");
        check!(
            !PreParserExpression::property().is_this_property(),
            c"!PreParserExpression::Property().IsThisProperty()"
        );
        check!(
            PreParserExpression::this_property().is_this_property(),
            c"PreParserExpression::ThisProperty().IsThisProperty()"
        );
        check!(
            !PreParserExpression::private_reference().is_this_property(),
            c"!PreParserExpression::PrivateReference().IsThisProperty()"
        );
        check!(
            PreParserExpression::this_private_reference().is_this_property(),
            c"PreParserExpression::ThisPrivateReference().IsThisProperty()"
        );
    }
}

pub static PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_default_expression_is_not_this_test_test_info() {
    *PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PreParserTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultExpressionIsNotThis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/preparser-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1010)).0), get_type_id_pre_parser_test(), SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 1010), SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/preparser-unittest.cc".p(), 1010), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPreParserTestDefaultExpressionIsNotThisTest>(TestFactoryImpl::<PreParserTestDefaultExpressionIsNotThisTest>::new_pre_parser_test_default_expression_is_not_this_test())).0).release().cast())
    };
}

impl PreParserTestDefaultExpressionIsNotThisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PreParserTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PreParserTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestDefaultExpressionIsNotThisTestVtable {
    pub destroy: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest),
    pub delete: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest),
    pub set_up: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest),
    pub tear_down: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest),
    pub test_body: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest),
    pub setup: unsafe fn(*mut PreParserTestDefaultExpressionIsNotThisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_VTABLE: rt::Const<(
    rt::VTable<PreParserTestDefaultExpressionIsNotThisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PreParserTestDefaultExpressionIsNotThisTestVtable {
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
