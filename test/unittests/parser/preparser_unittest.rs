// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/preparser-unittest.cc

use crate::imports::stdout;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_value::Value;
use crate::lib::functional::function_6;
use crate::lib::memory::{
    UniquePtrPreParserTestDefaultExpressionIsNotThisTest, UniquePtrPreParserTestLazyFunctionLengthTest,
    UniquePtrPreParserTestPreParserScopeAnalysisTest, UniquePtrPreParserTestProducingAndConsumingByteDataTest,
    UniquePtrPreParserTestRegress753896Test, UniquePtrPreParserTestTopLevelArrowFunctionsTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorWasmType;
use crate::opaque::ReportStatisticsModeTag;
use crate::src::api::api::Utils;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_13, cmp_eq_impl_2, cmp_eq_impl_i32_3, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::ScriptEventType;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleUndefinedString, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::{parse_function, parse_program};
use crate::src::parsing::preparse_data::{ConsumedPreparseData, PreparseDataBuilderByteData};
use crate::src::parsing::preparse_data_impl::{
    BaseConsumedPreparseDataByteData, ReadingScope, ZonePreparseData, ZoneVectorWrapper,
};
use crate::src::parsing::preparser::PreParserExpression;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_u8_3;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_pre_parser_test;
use crate::test_::unittests::parser::scope_test_helper::ScopeTestHelper;
use crate::test_::unittests::parser::unicode_helpers::utf8_length_helper;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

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
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl PreParserTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const PRE_PARSER_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: PreParserTestVtable {
        destroy: PreParserTest::destroy,
        delete: |p0| unsafe {
            PreParserTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestLazyFunctionLengthTest {
    pub base: PreParserTest,
}

impl PreParserTestLazyFunctionLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let script_source: *const i8 = c"function lazy(a, b, c) { } lazy".as_ptr();
        let lazy_function =
            DirectHandle::<JSFunction>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_js_function_str(
                this as *mut WithInternalIsolateMixinTestWithContext,
                script_source,
            ));
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(JSFunction::shared(lazy_function.arrow().arrow().arrow()), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>));
        let _cmp = cmp_eq_impl_i32_3(3, SharedFunctionInfo::length(shared.arrow().arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"3 == shared->length()");
        let length = DirectHandle::<Smi>::from_handle(WithInternalIsolateMixinTestWithContext::run_js_smi(
            this as *mut WithInternalIsolateMixinTestWithContext,
            c"lazy.length".as_ptr(),
        ));
        let mut value: i32 = 0;
        check!(
            Object::to_int32_object(TaggedObject::from_tagged_impl(length.deref_smi().base), &raw mut value),
            c"Object::ToInt32(*length, &value)"
        );
        check_eq!(3, value, c"3 == value");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestLazyFunctionLengthTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LazyFunctionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrPreParserTestLazyFunctionLengthTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestLazyFunctionLengthTest>>(TestFactoryImplVtable::<PreParserTestLazyFunctionLengthTest>::new_pre_parser_test_lazy_function_length_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTestLazyFunctionLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_LAZY_FUNCTION_LENGTH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
    type_info: std::ptr::null(),
    slots: PreParserTestLazyFunctionLengthTestVtable {
        destroy: PreParserTestLazyFunctionLengthTest::destroy,
        delete: |p0| unsafe {
            PreParserTestLazyFunctionLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PreParserTestLazyFunctionLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestPreParserScopeAnalysisTest {
    pub base: PreParserTest,
}

impl PreParserTestPreParserScopeAnalysisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        // Normal case (test function at the laziness boundary):
        // Arrow functions (they can never be at the laziness boundary):
        // Repeat the above mentioned cases with global 'use strict'
        // ... and with the test function declaring itself strict:
        // Methods containing skippable functions.
        // Corner case: function expression with name "arguments".
        // FIXME(marja): Generators and async functions
        let mut outers: [TestBodyOuter; 11] = [TestBodyOuter { code: c"function test(%s) { %s function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"var test2 = function test(%s) { %s function skippable() { } }; test2".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"function test() { (%s) => { %s }; function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: false, arrow: true }, TestBodyOuter { code: c"'use strict'; function test(%s) { %s function skippable() { } } test;".as_ptr(), strict_outer: true, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"'use strict'; var test2 = function test(%s) { %s \nfunction skippable() { } }; test2".as_ptr(), strict_outer: true, strict_test_function: false, arrow: false }, TestBodyOuter { code: c"'use strict'; function test() { (%s) => { %s };\nfunction skippable() { } } test;".as_ptr(), strict_outer: true, strict_test_function: false, arrow: true }, TestBodyOuter { code: c"function test(%s) { 'use strict'; %s function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"var test2 = function test(%s) { 'use strict'; %s \nfunction skippable() { } }; test2".as_ptr(), strict_outer: false, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"function test() { 'use strict'; (%s) => { %s };\nfunction skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: true, arrow: true }, TestBodyOuter { code: c"function get_method() {\n  class MyClass { test_method(%s) { %s function skippable() { } } }\n  var o = new MyClass(); return o.test_method;\n}\nget_method();".as_ptr(), strict_outer: true, strict_test_function: true, arrow: false }, TestBodyOuter { code: c"var test = function arguments(%s) { %s function skippable() { } };\ntest;\n".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }];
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
        *(inners as *mut TestBodyInner) = TestBodyInner::new(c"var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(1) = TestBodyInner::new(c"var1 = 5;".as_ptr());
        *(inners as *mut TestBodyInner).add(2) = TestBodyInner::new(c"if (true) {}".as_ptr());
        *(inners as *mut TestBodyInner).add(3) = TestBodyInner::new(c"function f1() {}".as_ptr());
        *(inners as *mut TestBodyInner).add(4) = TestBodyInner::new(c"test;".as_ptr());
        *(inners as *mut TestBodyInner).add(5) = TestBodyInner::new(c"test2;".as_ptr());
        *(inners as *mut TestBodyInner).add(6) = TestBodyInner::new(c"var var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(7) = TestBodyInner::new(c"var var1; var1 = 5;".as_ptr());
        *(inners as *mut TestBodyInner).add(8) = TestBodyInner::with_skip_and_precise(
            c"if (true) { var var1; }".as_ptr(),
            DONT_SKIP,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(9) = TestBodyInner::new(c"if (true) { var var1; var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(10) = TestBodyInner::new(c"var var1; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(11) =
            TestBodyInner::new(c"var var1; var1 = 5; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(12) = TestBodyInner::new(c"var var1; function f() { var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(13) =
            TestBodyInner::new(c"function f1() { f2(); } function f2() {}".as_ptr());
        *(inners as *mut TestBodyInner).add(14) = TestBodyInner::new(c"let var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(15) = TestBodyInner::new(c"let var1; var1 = 5;".as_ptr());
        *(inners as *mut TestBodyInner).add(16) = TestBodyInner::new(c"if (true) { let var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(17) = TestBodyInner::new(c"if (true) { let var1; var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(18) = TestBodyInner::new(c"let var1; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(19) =
            TestBodyInner::new(c"let var1; var1 = 5; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(20) = TestBodyInner::new(c"let var1; function f() { var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(21) = TestBodyInner::new(c"const var1 = 5;".as_ptr());
        *(inners as *mut TestBodyInner).add(22) = TestBodyInner::new(c"if (true) { const var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(23) =
            TestBodyInner::new(c"const var1 = 5; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(24) = TestBodyInner::new(c"function f1() { let var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(25) =
            TestBodyInner::new(c"var var1 = function f1() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(26) =
            TestBodyInner::new(c"let var1 = function f1() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(27) =
            TestBodyInner::new(c"const var1 = function f1() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(28) = TestBodyInner::new(c"var var1 = function() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(29) = TestBodyInner::new(c"let var1 = function() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(30) =
            TestBodyInner::new(c"const var1 = function() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(31) = TestBodyInner::new(c"function *f1() { let var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(32) =
            TestBodyInner::new(c"let var1 = function *f1() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(33) = TestBodyInner::new(c"let var1 = function*() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(34) = TestBodyInner::new(c"async function f1() { let var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(35) =
            TestBodyInner::new(c"let var1 = async function f1() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(36) =
            TestBodyInner::new(c"let var1 = async function() { let var2; };".as_ptr());
        *(inners as *mut TestBodyInner).add(37) = TestBodyInner::new(c"var var1; var var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(38) = TestBodyInner::new(c"var var1; var var1; var1 = 5;".as_ptr());
        *(inners as *mut TestBodyInner).add(39) = TestBodyInner::new(c"var var1; if (true) { var var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(40) = TestBodyInner::new(c"if (true) { var var1; var var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(41) =
            TestBodyInner::new(c"var var1; if (true) { var var1; var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(42) =
            TestBodyInner::new(c"if (true) { var var1; var var1; var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(43) =
            TestBodyInner::new(c"var var1; var var1; function f() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(44) =
            TestBodyInner::new(c"var var1; var var1; function f() { var1 = 5; }".as_ptr());
        *(inners as *mut TestBodyInner).add(45) = TestBodyInner::new(c"var var1; if (true) { var var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(46) = TestBodyInner::new(c"var var1; if (true) { let var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(47) = TestBodyInner::new(c"let var1; if (true) { let var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(48) =
            TestBodyInner::new(c"var var1; if (true) { const var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(49) =
            TestBodyInner::new(c"const var1 = 0; if (true) { const var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(50) =
            TestBodyInner::new(c"if (true) { if (true) { function f() { var var1 = 5; } } }".as_ptr());
        *(inners as *mut TestBodyInner).add(51) = TestBodyInner::new(c"arguments;".as_ptr());
        *(inners as *mut TestBodyInner).add(52) = TestBodyInner::with_skip(c"arguments = 5;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(53) = TestBodyInner::new(c"if (true) { arguments; }".as_ptr());
        *(inners as *mut TestBodyInner).add(54) =
            TestBodyInner::with_skip(c"if (true) { arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(55) = TestBodyInner::new(c"() => { arguments; };".as_ptr());
        *(inners as *mut TestBodyInner).add(56) =
            TestBodyInner::with_s(c"var1, var2, var3".as_ptr(), c"arguments;".as_ptr());
        *(inners as *mut TestBodyInner).add(57) =
            TestBodyInner::with_s_and_skip(c"var1, var2, var3".as_ptr(), c"arguments = 5;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(58) =
            TestBodyInner::with_s(c"var1, var2, var3".as_ptr(), c"() => { arguments; };".as_ptr());
        *(inners as *mut TestBodyInner).add(59) = TestBodyInner::with_s_and_skip(
            c"var1, var2, var3".as_ptr(),
            c"() => { arguments = 5; };".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(60) = TestBodyInner::new(c"this;".as_ptr());
        *(inners as *mut TestBodyInner).add(61) = TestBodyInner::new(c"if (true) { this; }".as_ptr());
        *(inners as *mut TestBodyInner).add(62) = TestBodyInner::new(c"() => { this; };".as_ptr());
        *(inners as *mut TestBodyInner).add(63) = TestBodyInner::with_skip(c"var arguments;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(64) =
            TestBodyInner::with_skip(c"var arguments; arguments = 5;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(65) = TestBodyInner::with_skip_and_precise(
            c"if (true) { var arguments; }".as_ptr(),
            SKIP_STRICT,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(66) =
            TestBodyInner::with_skip(c"if (true) { var arguments; arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(67) =
            TestBodyInner::with_skip(c"var arguments; function f() { arguments; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(68) = TestBodyInner::with_skip(
            c"var arguments; arguments = 5; function f() { arguments; }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(69) =
            TestBodyInner::with_skip(c"var arguments; function f() { arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(70) = TestBodyInner::with_skip(c"let arguments;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(71) =
            TestBodyInner::with_skip(c"let arguments; arguments = 5;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(72) =
            TestBodyInner::with_skip(c"if (true) { let arguments; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(73) =
            TestBodyInner::with_skip(c"if (true) { let arguments; arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(74) =
            TestBodyInner::with_skip(c"let arguments; function f() { arguments; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(75) = TestBodyInner::with_skip(
            c"let arguments; arguments = 5; function f() { arguments; }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(76) =
            TestBodyInner::with_skip(c"let arguments; function f() { arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(77) =
            TestBodyInner::with_skip(c"const arguments = 5;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(78) =
            TestBodyInner::with_skip(c"if (true) { const arguments = 5; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(79) =
            TestBodyInner::with_skip(c"const arguments = 5; function f() { arguments; }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(80) = TestBodyInner::new(c"var [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut TestBodyInner).add(81) =
            TestBodyInner::new(c"var [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr());
        *(inners as *mut TestBodyInner).add(82) =
            TestBodyInner::new(c"var [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr());
        *(inners as *mut TestBodyInner).add(83) = TestBodyInner::new(c"var [var1, ...var2] = [1, 2, 3];".as_ptr());
        *(inners as *mut TestBodyInner).add(84) =
            TestBodyInner::new(c"var {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr());
        *(inners as *mut TestBodyInner).add(85) =
            TestBodyInner::new(c"var {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr());
        *(inners as *mut TestBodyInner).add(86) =
            TestBodyInner::new(c"var {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr());
        *(inners as *mut TestBodyInner).add(87) = TestBodyInner::new(c"let [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut TestBodyInner).add(88) =
            TestBodyInner::new(c"let [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr());
        *(inners as *mut TestBodyInner).add(89) =
            TestBodyInner::new(c"let [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr());
        *(inners as *mut TestBodyInner).add(90) = TestBodyInner::new(c"let [var1, ...var2] = [1, 2, 3];".as_ptr());
        *(inners as *mut TestBodyInner).add(91) =
            TestBodyInner::new(c"let {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr());
        *(inners as *mut TestBodyInner).add(92) =
            TestBodyInner::new(c"let {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr());
        *(inners as *mut TestBodyInner).add(93) =
            TestBodyInner::new(c"let {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr());
        *(inners as *mut TestBodyInner).add(94) = TestBodyInner::new(c"const [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut TestBodyInner).add(95) =
            TestBodyInner::new(c"const [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr());
        *(inners as *mut TestBodyInner).add(96) =
            TestBodyInner::new(c"const [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr());
        *(inners as *mut TestBodyInner).add(97) = TestBodyInner::new(c"const [var1, ...var2] = [1, 2, 3];".as_ptr());
        *(inners as *mut TestBodyInner).add(98) =
            TestBodyInner::new(c"const {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr());
        *(inners as *mut TestBodyInner).add(99) =
            TestBodyInner::new(c"const {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr());
        *(inners as *mut TestBodyInner).add(100) =
            TestBodyInner::new(c"const {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr());
        *(inners as *mut TestBodyInner).add(101) =
            TestBodyInner::new(c"var [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(102) =
            TestBodyInner::new(c"var {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(103) =
            TestBodyInner::new(c"let [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(104) =
            TestBodyInner::new(c"let {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(105) =
            TestBodyInner::new(c"const [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(106) =
            TestBodyInner::new(c"const {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(107) = TestBodyInner::new(c"test;".as_ptr());
        *(inners as *mut TestBodyInner).add(108) = TestBodyInner::new(c"function f1() { f1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(109) =
            TestBodyInner::new(c"function f1() { function f2() { f1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(110) =
            TestBodyInner::with_skip(c"function arguments() {}".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(111) =
            TestBodyInner::with_skip(c"function f1() {} function f1() {}".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(112) = TestBodyInner::new(c"var f1; function f1() {}".as_ptr());
        *(inners as *mut TestBodyInner).add(113) = TestBodyInner::new(c"test = 3;".as_ptr());
        *(inners as *mut TestBodyInner).add(114) = TestBodyInner::new(c"function f1() { f1 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(115) = TestBodyInner::new(c"function f1() { f1; } f1 = 3;".as_ptr());
        *(inners as *mut TestBodyInner).add(116) =
            TestBodyInner::with_skip(c"function arguments() {} arguments = 8;".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(117) =
            TestBodyInner::with_skip(c"function f1() {} f1 = 3; function f1() {}".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(118) = TestBodyInner::new(c"var var1; eval('');".as_ptr());
        *(inners as *mut TestBodyInner).add(119) =
            TestBodyInner::new(c"var var1; function f1() { eval(''); }".as_ptr());
        *(inners as *mut TestBodyInner).add(120) = TestBodyInner::new(c"let var1; eval('');".as_ptr());
        *(inners as *mut TestBodyInner).add(121) =
            TestBodyInner::new(c"let var1; function f1() { eval(''); }".as_ptr());
        *(inners as *mut TestBodyInner).add(122) = TestBodyInner::new(c"const var1 = 10; eval('');".as_ptr());
        *(inners as *mut TestBodyInner).add(123) =
            TestBodyInner::new(c"const var1 = 10; function f1() { eval(''); }".as_ptr());
        *(inners as *mut TestBodyInner).add(124) =
            TestBodyInner::new(c"for (var var1 = 0; var1 < 10; ++var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(125) =
            TestBodyInner::new(c"for (let var1 = 0; var1 < 10; ++var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(126) =
            TestBodyInner::new(c"for (const var1 = 0; var1 < 10; ++var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(127) =
            TestBodyInner::new(c"for (var var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(128) =
            TestBodyInner::new(c"for (let var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(129) =
            TestBodyInner::new(c"for (const var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(130) = TestBodyInner::new(c"for (var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(131) = TestBodyInner::new(c"for (var var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(132) = TestBodyInner::new(c"for (let var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(133) = TestBodyInner::new(c"for (const var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(134) = TestBodyInner::new(c"for (var1 of [1, 2]) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(135) = TestBodyInner::new(c"for (var var1 of [1, 2]) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(136) = TestBodyInner::new(c"for (let var1 of [1, 2]) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(137) = TestBodyInner::new(c"for (const var1 of [1, 2]) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(138) = TestBodyInner::new(c"for (var1 of [1, 2]) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(139) =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(140) =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(141) =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(142) =
            TestBodyInner::new(c"for (var1 of [1, 2]) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(143) =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(144) =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(145) =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(146) =
            TestBodyInner::new(c"for (var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(147) =
            TestBodyInner::new(c"for (var var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(148) =
            TestBodyInner::new(c"for (let var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(149) =
            TestBodyInner::new(c"for (const var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(150) = TestBodyInner::new(c"for (var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(151) = TestBodyInner::new(c"for (var var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(152) = TestBodyInner::new(c"for (let var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(153) = TestBodyInner::new(c"for (const var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(154) = TestBodyInner::new(c"for (var1 in {a: 6}) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(155) = TestBodyInner::new(c"for (var var1 in {a: 6}) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(156) = TestBodyInner::new(c"for (let var1 in {a: 6}) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(157) = TestBodyInner::new(c"for (const var1 in {a: 6}) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(158) = TestBodyInner::new(c"for (var1 in {a: 6}) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(159) =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(160) =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(161) =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { var1 = 0; }".as_ptr());
        *(inners as *mut TestBodyInner).add(162) =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(163) =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(164) =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(165) =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(166) =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(167) =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(168) =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(169) =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(170) =
            TestBodyInner::new(c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(171) =
            TestBodyInner::new(c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(172) =
            TestBodyInner::new(c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(173) =
            TestBodyInner::new(c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(174) =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(175) =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(176) =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(177) =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(178) =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(179) =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(180) =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(181) =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(182) =
            TestBodyInner::new(c"for ([var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(183) =
            TestBodyInner::new(c"for (var [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(184) =
            TestBodyInner::new(c"for (let [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(185) =
            TestBodyInner::new(c"for (const [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(186) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(187) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(188) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var2; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(189) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1; var2; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(190) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1 = 0; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(191) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var2 = 0; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(192) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { var1 = 0; var2 = 0; }] of [[1]]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(193) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(194) =
            TestBodyInner::new(c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(195) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(196) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(197) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2 = 0; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(198) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; var2 = 0; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(199) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(200) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var2; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(201) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(202) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(203) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var2; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(204) = TestBodyInner::new(
            c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(205) =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 < 2; ++var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(206) =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 < 2; ++var1) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(207) =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(208) =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(209) =
            TestBodyInner::new(c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1 = 6; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(210) =
            TestBodyInner::new(c"var var1 = 0; for(var1; var1 < 2; ++var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(211) =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 < 2; ++var1) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(212) =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(213) =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(214) =
            TestBodyInner::new(c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1 = 6; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(215) = TestBodyInner::new(c"if (true) { function f1() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(216) =
            TestBodyInner::with_skip(c"if (true) { function f1() {} function f1() {} }".as_ptr(), SKIP_STRICT);
        *(inners as *mut TestBodyInner).add(217) =
            TestBodyInner::new(c"if (true) { if (true) { function f1() {} } }".as_ptr());
        *(inners as *mut TestBodyInner).add(218) = TestBodyInner::with_skip(
            c"if (true) { if (true) { function f1() {} function f1() {} } }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(219) =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(220) =
            TestBodyInner::new(c"if (true) { function f1() {} function foo() { f1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(221) =
            TestBodyInner::new(c"if (true) { function f1() {} } function foo() { f1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(222) = TestBodyInner::with_skip(
            c"if (true) { function f1() {} function f1() {} function foo() { f1; } }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(223) = TestBodyInner::with_skip(
            c"if (true) { function f1() {} function f1() {} } function foo() { f1; }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(224) =
            TestBodyInner::new(c"if (true) { if (true) { function f1() {} } function foo() { f1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(225) = TestBodyInner::with_skip(
            c"if (true) { if (true) { function f1() {} function f1() {} } function foo() { f1; } }".as_ptr(),
            SKIP_STRICT,
        );
        *(inners as *mut TestBodyInner).add(226) =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; function foo() { f1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(227) =
            TestBodyInner::new(c"if (true) { function f1() {} f1 = 3; } function foo() { f1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(228) =
            TestBodyInner::new(c"var f1 = 1; if (true) { function f1() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(229) =
            TestBodyInner::new(c"var f1 = 1; if (true) { function f1() {} } function foo() { f1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(230) =
            TestBodyInner::new(c"if (true) { function f1() {} function f2() { f1(); } }".as_ptr());
        *(inners as *mut TestBodyInner).add(231) = TestBodyInner::new(c"if (true) { function *f1() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(232) = TestBodyInner::new(c"if (true) { async function f1() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(233) =
            TestBodyInner::new(c"try { } catch(var1) { if (true) { function var1() {} } }".as_ptr());
        *(inners as *mut TestBodyInner).add(234) = TestBodyInner::with_s(c"var1".as_ptr(), rt::EMPTY.as_ptr());
        *(inners as *mut TestBodyInner).add(235) = TestBodyInner::with_s(c"var1".as_ptr(), c"var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(236) = TestBodyInner::with_s(c"var1".as_ptr(), c"var1 = 9;".as_ptr());
        *(inners as *mut TestBodyInner).add(237) =
            TestBodyInner::with_s(c"var1".as_ptr(), c"function f1() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(238) =
            TestBodyInner::with_s(c"var1".as_ptr(), c"function f1() { var1 = 9; }".as_ptr());
        *(inners as *mut TestBodyInner).add(239) = TestBodyInner::with_s(c"var1, var2".as_ptr(), rt::EMPTY.as_ptr());
        *(inners as *mut TestBodyInner).add(240) = TestBodyInner::with_s(c"var1, var2".as_ptr(), c"var2;".as_ptr());
        *(inners as *mut TestBodyInner).add(241) = TestBodyInner::with_s(c"var1, var2".as_ptr(), c"var2 = 9;".as_ptr());
        *(inners as *mut TestBodyInner).add(242) =
            TestBodyInner::with_s(c"var1, var2".as_ptr(), c"function f1() { var2; }".as_ptr());
        *(inners as *mut TestBodyInner).add(243) =
            TestBodyInner::with_s(c"var1, var2".as_ptr(), c"function f1() { var2 = 9; }".as_ptr());
        *(inners as *mut TestBodyInner).add(244) = TestBodyInner::with_s(c"var1, var2".as_ptr(), c"var1;".as_ptr());
        *(inners as *mut TestBodyInner).add(245) = TestBodyInner::with_s(c"var1, var2".as_ptr(), c"var1 = 9;".as_ptr());
        *(inners as *mut TestBodyInner).add(246) =
            TestBodyInner::with_s(c"var1, var2".as_ptr(), c"function f1() { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(247) =
            TestBodyInner::with_s(c"var1, var2".as_ptr(), c"function f1() { var1 = 9; }".as_ptr());
        *(inners as *mut TestBodyInner).add(248) =
            TestBodyInner::with_s_and_skip(c"var1, var1".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT | SKIP_ARROW);
        *(inners as *mut TestBodyInner).add(249) =
            TestBodyInner::with_s_and_skip(c"var1, var1".as_ptr(), c"var1;".as_ptr(), SKIP_STRICT | SKIP_ARROW);
        *(inners as *mut TestBodyInner).add(250) =
            TestBodyInner::with_s_and_skip(c"var1, var1".as_ptr(), c"var1 = 9;".as_ptr(), SKIP_STRICT | SKIP_ARROW);
        *(inners as *mut TestBodyInner).add(251) = TestBodyInner::with_s_and_skip(
            c"var1, var1".as_ptr(),
            c"function f1() { var1; }".as_ptr(),
            SKIP_STRICT | SKIP_ARROW,
        );
        *(inners as *mut TestBodyInner).add(252) = TestBodyInner::with_s_and_skip(
            c"var1, var1".as_ptr(),
            c"function f1() { var1 = 9; }".as_ptr(),
            SKIP_STRICT | SKIP_ARROW,
        );
        *(inners as *mut TestBodyInner).add(253) =
            TestBodyInner::with_s_and_skip(c"...var2".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(254) =
            TestBodyInner::with_s_and_skip(c"...var2".as_ptr(), c"var2;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(255) =
            TestBodyInner::with_s_and_skip(c"...var2".as_ptr(), c"var2 = 9;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(256) = TestBodyInner::with_s_and_skip(
            c"...var2".as_ptr(),
            c"function f1() { var2; }".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(257) = TestBodyInner::with_s_and_skip(
            c"...var2".as_ptr(),
            c"function f1() { var2 = 9; }".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(258) =
            TestBodyInner::with_s_and_skip(c"var1, ...var2".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(259) =
            TestBodyInner::with_s_and_skip(c"var1, ...var2".as_ptr(), c"var2;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(260) =
            TestBodyInner::with_s_and_skip(c"var1, ...var2".as_ptr(), c"var2 = 9;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(261) = TestBodyInner::with_s_and_skip(
            c"var1, ...var2".as_ptr(),
            c"function f1() { var2; }".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(262) = TestBodyInner::with_s_and_skip(
            c"var1, ...var2".as_ptr(),
            c"function f1() { var2 = 9; }".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(263) =
            TestBodyInner::with_s_and_skip(c"var1 = 3".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(264) =
            TestBodyInner::with_s_and_skip(c"var1, var2 = var1".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(265) = TestBodyInner::with_s_and_skip(
            c"var1, var2 = 4, ...var3".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(266) =
            TestBodyInner::with_s_and_skip(c"[]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(267) =
            TestBodyInner::with_s_and_skip(c"{}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(268) =
            TestBodyInner::with_s_and_skip(c"[var1]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(269) =
            TestBodyInner::with_s_and_skip(c"{name1: var1}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(270) =
            TestBodyInner::with_s_and_skip(c"{var1}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(271) =
            TestBodyInner::with_s_and_skip(c"[var1]".as_ptr(), c"var1;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(272) =
            TestBodyInner::with_s_and_skip(c"{name1: var1}".as_ptr(), c"var1;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(273) =
            TestBodyInner::with_s_and_skip(c"{name1: var1}".as_ptr(), c"name1;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(274) =
            TestBodyInner::with_s_and_skip(c"{var1}".as_ptr(), c"var1;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(275) =
            TestBodyInner::with_s_and_skip(c"[var1]".as_ptr(), c"var1 = 16;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(276) =
            TestBodyInner::with_s_and_skip(c"{name1: var1}".as_ptr(), c"var1 = 16;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(277) =
            TestBodyInner::with_s_and_skip(c"{name1: var1}".as_ptr(), c"name1 = 16;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(278) =
            TestBodyInner::with_s_and_skip(c"{var1}".as_ptr(), c"var1 = 16;".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(279) =
            TestBodyInner::with_s_and_skip(c"[var1]".as_ptr(), c"() => { var1; };".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(280) = TestBodyInner::with_s_and_skip(
            c"{name1: var1}".as_ptr(),
            c"() => { var1; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(281) = TestBodyInner::with_s_and_skip(
            c"{name1: var1}".as_ptr(),
            c"() => { name1; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(282) =
            TestBodyInner::with_s_and_skip(c"{var1}".as_ptr(), c"() => { var1; };".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(283) =
            TestBodyInner::with_s_and_skip(c"[var1, var2, var3]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(284) = TestBodyInner::with_s_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(285) =
            TestBodyInner::with_s_and_skip(c"{var1, var2, var3}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(286) = TestBodyInner::with_s_and_skip(
            c"[var1, var2, var3]".as_ptr(),
            c"() => { var2 = 16;};".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(287) = TestBodyInner::with_s_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
            c"() => { var2 = 16;};".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(288) = TestBodyInner::with_s_and_skip(
            c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
            c"() => { name2 = 16;};".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(289) = TestBodyInner::with_s_and_skip(
            c"{var1, var2, var3}".as_ptr(),
            c"() => { var2 = 16;};".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(290) = TestBodyInner::with_s_and_skip(
            c"[var1, [var2, var3], {var4, name5: [var5, var6]}]".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(291) = TestBodyInner::with_s_and_skip(c"var1, [var2], var3 = 24, [var4, var5] = [2, 4], var6, {var7}, var8, {name9: var9, name10: var10}, ...var11".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(292) =
            TestBodyInner::with_s_and_skip(c"var1 = {} = {}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(293) =
            TestBodyInner::with_s_and_skip(c"var1, ...[var2]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(294) = TestBodyInner::with_s_and_skip(
            c"var1, ...[var2]".as_ptr(),
            c"() => { var2; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(295) =
            TestBodyInner::with_s_and_skip(c"var1, ...{0: var2}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(296) = TestBodyInner::with_s_and_skip(
            c"var1, ...{0: var2}".as_ptr(),
            c"() => { var2; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(297) =
            TestBodyInner::with_s_and_skip(c"var1, ...[]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(298) =
            TestBodyInner::with_s_and_skip(c"var1, ...{}".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(299) =
            TestBodyInner::with_s_and_skip(c"var1, ...[var2, var3]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(300) = TestBodyInner::with_s_and_skip(
            c"var1, ...{0: var2, 1: var3}".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(301) =
            TestBodyInner::with_s_and_skip(c"[var1, var2] = [2, 4]".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(302) = TestBodyInner::with_s_and_skip(
            c"{var1, var2} = {var1: 3, var2: 3}".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(303) = TestBodyInner::with_s_and_skip(
            c"[var1 = 4, var2 = var1]".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(304) = TestBodyInner::with_s_and_skip(
            c"{var1 = 4, var2 = var1}".as_ptr(),
            rt::EMPTY.as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(305) =
            TestBodyInner::with_s(c"var1, var2".as_ptr(), c"var var1 = 16; () => { var1 = 17; };".as_ptr());
        *(inners as *mut TestBodyInner).add(306) = TestBodyInner::with_s_and_skip(
            c"[var1, var2]".as_ptr(),
            c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(307) = TestBodyInner::with_s_and_skip(
            c"{var1, var2}".as_ptr(),
            c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(308) = TestBodyInner::with_s_and_skip(
            c"var1, var2, ...var3".as_ptr(),
            c"var var3 = 16; () => { var3 = 17; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(309) = TestBodyInner::with_s_and_skip(
            c"var1, var2 = var1".as_ptr(),
            c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
            SKIP_STRICT_FUNCTION,
        );
        *(inners as *mut TestBodyInner).add(310) = TestBodyInner::with_s_and_skip_and_precise(
            c"var1, var2".as_ptr(),
            c"for (;;) { function var1() { } }".as_ptr(),
            DONT_SKIP,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(311) = TestBodyInner::with_s_and_skip_and_precise(
            c"var1, var2 = eval(''), var3".as_ptr(),
            c"let var4 = 0;".as_ptr(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(312) = TestBodyInner::with_s_and_skip_and_precise(
            c"var1, var2 = eval(''), var3 = eval('')".as_ptr(),
            c"let var4 = 0;".as_ptr(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(313) = TestBodyInner::with_s_and_skip_and_precise(
            c"var1, var2 = (var3, var4 = eval(''), var5) => { let var6; }, var7".as_ptr(),
            c"let var8 = 0;".as_ptr(),
            SKIP_STRICT_FUNCTION,
            PreciseMaybeAssigned::NO,
        );
        *(inners as *mut TestBodyInner).add(314) =
            TestBodyInner::with_s_and_skip(c"var1 = 1, var2 = 2".as_ptr(), c"eval('');".as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut TestBodyInner).add(315) = TestBodyInner::new(c"try { } catch(var1) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(316) = TestBodyInner::new(c"try { } catch(var1) { var1; }".as_ptr());
        *(inners as *mut TestBodyInner).add(317) = TestBodyInner::new(c"try { } catch(var1) { var1 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(318) =
            TestBodyInner::new(c"try { } catch(var1) { function f() { var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(319) =
            TestBodyInner::new(c"try { } catch(var1) { function f() { var1 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(320) =
            TestBodyInner::new(c"try { } catch({var1, var2}) { function f() { var1 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(321) =
            TestBodyInner::new(c"try { } catch([var1, var2]) { function f() { var1 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(322) =
            TestBodyInner::new(c"try { } catch({var1 = 1, var2: var3 = 2}) { function f() { var1; var3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(323) =
            TestBodyInner::new(c"try { } catch([var1 = 1, var2 = 2]) { function f() { var1; var2; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(324) = TestBodyInner::new(c"try { } catch({}) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(325) = TestBodyInner::new(c"try { } catch([]) { }".as_ptr());
        *(inners as *mut TestBodyInner).add(326) =
            TestBodyInner::new(c"try { } catch(var1) { var var1 = 3; }".as_ptr());
        *(inners as *mut TestBodyInner).add(327) =
            TestBodyInner::new(c"try { } catch(var1) { var var1 = 3; function f() { var1 = 3; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(328) = TestBodyInner::new(c"class MyClass {}".as_ptr());
        *(inners as *mut TestBodyInner).add(329) = TestBodyInner::new(c"var1 = class MyClass {};".as_ptr());
        *(inners as *mut TestBodyInner).add(330) = TestBodyInner::new(c"var var1 = class MyClass {};".as_ptr());
        *(inners as *mut TestBodyInner).add(331) = TestBodyInner::new(c"let var1 = class MyClass {};".as_ptr());
        *(inners as *mut TestBodyInner).add(332) = TestBodyInner::new(c"const var1 = class MyClass {};".as_ptr());
        *(inners as *mut TestBodyInner).add(333) = TestBodyInner::new(c"var var1 = class {};".as_ptr());
        *(inners as *mut TestBodyInner).add(334) = TestBodyInner::new(c"let var1 = class {};".as_ptr());
        *(inners as *mut TestBodyInner).add(335) = TestBodyInner::new(c"const var1 = class {};".as_ptr());
        *(inners as *mut TestBodyInner).add(336) = TestBodyInner::new(c"class MyClass { constructor() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(337) =
            TestBodyInner::new(c"class MyClass { constructor() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(338) =
            TestBodyInner::new(c"class MyClass { constructor() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(339) =
            TestBodyInner::new(c"class MyClass { constructor() { var var1; function foo() { var1 = 11; } } }".as_ptr());
        *(inners as *mut TestBodyInner).add(340) = TestBodyInner::new(c"class MyClass { m() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(341) = TestBodyInner::new(c"class MyClass { m() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(342) =
            TestBodyInner::new(c"class MyClass { m() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(343) =
            TestBodyInner::new(c"class MyClass { m() { var var1; function foo() { var1 = 11; } } }".as_ptr());
        *(inners as *mut TestBodyInner).add(344) = TestBodyInner::new(c"class MyClass { static m() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(345) =
            TestBodyInner::new(c"class MyClass { static m() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(346) =
            TestBodyInner::new(c"class MyClass { static m() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(347) =
            TestBodyInner::new(c"class MyClass { static m() { var var1; function foo() { var1 = 11; } } }".as_ptr());
        *(inners as *mut TestBodyInner).add(348) =
            TestBodyInner::new(c"class MyBase {} class MyClass extends MyBase {}".as_ptr());
        *(inners as *mut TestBodyInner).add(349) =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(350) =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { super(); } }".as_ptr());
        *(inners as *mut TestBodyInner).add(351) =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(352) =
            TestBodyInner::new(c"class MyClass extends MyBase { constructor() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(353) = TestBodyInner::new(
            c"class MyClass extends MyBase { constructor() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(354) =
            TestBodyInner::new(c"class MyClass extends MyBase { m() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(355) =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { super.foo; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(356) =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(357) =
            TestBodyInner::new(c"class MyClass extends MyBase { m() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(358) = TestBodyInner::new(
            c"class MyClass extends MyBase { m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(359) =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() {} }".as_ptr());
        *(inners as *mut TestBodyInner).add(360) =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { super.foo; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(361) =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { var var1; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(362) =
            TestBodyInner::new(c"class MyClass extends MyBase { static m() { var var1 = 11; } }".as_ptr());
        *(inners as *mut TestBodyInner).add(363) = TestBodyInner::new(
            c"class MyClass extends MyBase { static m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
        );
        *(inners as *mut TestBodyInner).add(364) = TestBodyInner::new(c"class X { ['bar'] = 1; }; new X;".as_ptr());
        *(inners as *mut TestBodyInner).add(365) =
            TestBodyInner::new(c"class X { static ['foo'] = 2; }; new X;".as_ptr());
        *(inners as *mut TestBodyInner).add(366) =
            TestBodyInner::new(c"class X { ['bar'] = 1; static ['foo'] = 2; }; new X;".as_ptr());
        *(inners as *mut TestBodyInner).add(367) = TestBodyInner::new(c"class X { #x = 1 }; new X;".as_ptr());
        *(inners as *mut TestBodyInner).add(368) =
            TestBodyInner::new(c"function t() { return class { #x = 1 }; } new t();".as_ptr());
        let _inners = rt::guard(inners);
        let mut i: u32 = 0;
        while (i as usize) < arraysize!(outers) {
            let outer = *(&raw mut outers as *mut TestBodyOuter).offset(i as isize);
            let mut j: u32 = 0;
            while (j as usize) < rt::len(inners) {
                'next: {
                    rt::scoped!(
                        TestBodyInner,
                        inner = TestBodyInner::new_copy((inners as *mut TestBodyInner).offset(j as isize))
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
                    let mut program = rt::room!(UniqueArray<i8>);
                    <UniqueArray<i8>>::new_for_overwrite(&raw mut program, len.wrapping_add(1) as usize);
                    let _program = rt::guard(&raw mut program);
                    sn_print_f(
                        <UniqueArray<i8>>::as_span(&raw const program),
                        code,
                        rt::va!(inner.params, inner.source),
                    );
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
                    let source = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
                        factory,
                        basic_string_view::<i8, CharTraitsI8>::from_s(<UniqueArray<i8>>::begin(&raw const program)),
                    ));
                    String::print_on(source.arrow().arrow().arrow(), *stdout.p());
                    rt::printf(c"\n".as_ptr(), rt::va!());
                    // Compile and run the script to get a pointer to the lazy function.
                    let v = MaybeLocal::<Value>::to_local_checked(&mut WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::try_run_js(
                        this as *mut WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >,
                        <UniqueArray<i8>>::begin(&raw const program),
                    ));
                    let o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
                    let f = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(o);
                    let shared = DirectHandle::<SharedFunctionInfo>::with_object(
                        JSFunction::shared(f.arrow().arrow().arrow()),
                        isolate,
                    );
                    check!(
                        SharedFunctionInfo::has_uncompiled_data_with_preparse_data(
                            shared.arrow().arrow().arrow(),
                            IsolateForSandbox::new::<Isolate>(isolate)
                        ),
                        c"shared->HasUncompiledDataWithPreparseData(isolate)"
                    );
                    let produced_data_on_heap = Handle::<PreparseData>::with_object(
                        UncompiledDataWithPreparseData::preparse_data(
                            SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                shared.arrow().arrow().arrow(),
                                IsolateForSandbox::new::<Isolate>(isolate),
                            )
                            .arrow(),
                        ),
                        isolate,
                    );
                    let mut flags = UnoptimizedCompileFlags::for_function_compile(isolate, shared.deref());
                    UnoptimizedCompileFlags::set_is_lazy_compile(&raw mut flags, true);
                    // Parse the lazy function using the scope data.
                    rt::scoped!(UnoptimizedCompileState, using_scope_state = UnoptimizedCompileState::new());
                    rt::object!(
                        using_scope_data =
                            ParseInfo::construct(isolate, flags, &raw mut using_scope_state, reusable_state)
                    );
                    ParseInfo::set_consumed_preparse_data(
                        using_scope_data,
                        ConsumedPreparseData::for_(isolate, produced_data_on_heap),
                    );
                    check!(parse_function(using_scope_data, shared, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::from_move(true)), c"i::parsing::ParseFunction(&using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we skipped at least one function inside that scope.
                    let scope_with_skipped_functions = FunctionLiteral::scope(ParseInfo::literal(using_scope_data));
                    check!(
                        ScopeTestHelper::has_skipped_function_inside(scope_with_skipped_functions as *mut Scope),
                        c"i::ScopeTestHelper::HasSkippedFunctionInside( scope_with_skipped_functions)"
                    );
                    // Parse the lazy function again eagerly to produce baseline data.
                    rt::scoped!(UnoptimizedCompileState, not_using_scope_state = UnoptimizedCompileState::new());
                    rt::object!(
                        not_using_scope_data =
                            ParseInfo::construct(isolate, flags, &raw mut not_using_scope_state, reusable_state)
                    );
                    check!(parse_function(not_using_scope_data, shared, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::from_move(true)), c"i::parsing::ParseFunction(&not_using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we didn't skip anything (there's no preparsed scope data,
                    // so we cannot skip).
                    let scope_without_skipped_functions =
                        FunctionLiteral::scope(ParseInfo::literal(not_using_scope_data));
                    check!(
                        !ScopeTestHelper::has_skipped_function_inside(scope_without_skipped_functions as *mut Scope),
                        c"!i::ScopeTestHelper::HasSkippedFunctionInside( scope_without_skipped_functions)"
                    );
                    // Verify that scope allocation gave the same results when parsing w/ the
                    // scope data (and skipping functions), and when parsing without.
                    ScopeTestHelper::compare_scopes(
                        scope_without_skipped_functions as *mut Scope,
                        scope_with_skipped_functions as *mut Scope,
                        matches!(inner.precise_maybe_assigned, PreciseMaybeAssigned::YES),
                    );
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_pre_parser_scope_analysis_test_test_info() {
    *PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestPreParserScopeAnalysisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PreParserScopeAnalysis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrPreParserTestPreParserScopeAnalysisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestPreParserScopeAnalysisTest>>(TestFactoryImplVtable::<PreParserTestPreParserScopeAnalysisTest>::new_pre_parser_test_pre_parser_scope_analysis_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyOuter {
    pub code: *const i8,
    pub strict_outer: bool,
    pub strict_test_function: bool,
    pub arrow: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBodyInner {
    pub params: *const i8,
    pub source: *const i8,
    pub skip: SkipTests,
    pub precise_maybe_assigned: PreciseMaybeAssigned,
    pub prologue: function_6,
    pub epilogue: function_6,
}

impl TestBodyInner {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self {
            params: (*p1).params,
            source: (*p1).source,
            skip: (*p1).skip,
            precise_maybe_assigned: (*p1).precise_maybe_assigned,
            prologue: function_6::new_copy(&raw const (*p1).prologue),
            epilogue: function_6::new_copy(&raw const (*p1).epilogue),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        function_6::destroy(&raw mut (*this).epilogue);
        function_6::destroy(&raw mut (*this).prologue);
    }

    /// NOLINT
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn with_skip(s: *const i8, skip: SkipTests) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn with_skip_and_precise(s: *const i8, skip: SkipTests, precise: PreciseMaybeAssigned) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip,
            precise_maybe_assigned: precise,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn with_s(p: *const i8, s: *const i8) -> Self {
        Self {
            params: p,
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn with_s_and_skip(p: *const i8, s: *const i8, skip: SkipTests) -> Self {
        Self {
            params: p,
            source: s,
            skip,
            precise_maybe_assigned: PreciseMaybeAssigned::YES,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn with_s_and_skip_and_precise(
        p: *const i8,
        s: *const i8,
        skip: SkipTests,
        precise: PreciseMaybeAssigned,
    ) -> Self {
        Self {
            params: p,
            source: s,
            skip,
            precise_maybe_assigned: precise,
            prologue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: function_6::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }
}

impl rt::Destroy for TestBodyInner {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestBodyInner) { TestBodyInner::destroy(this) }
}

impl PreParserTestPreParserScopeAnalysisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_PRE_PARSER_SCOPE_ANALYSIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
    type_info: std::ptr::null(),
    slots: PreParserTestPreParserScopeAnalysisTestVtable {
        destroy: PreParserTestPreParserScopeAnalysisTest::destroy,
        delete: |p0| unsafe {
            PreParserTestPreParserScopeAnalysisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PreParserTestPreParserScopeAnalysisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl PreParserTestRegress753896Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"function lazy() { let v = 0; if (true) { var v = 0; } }".as_ptr(),
                __size: 55,
                _of: std::marker::PhantomData,
            },
        ));
        let script = DirectHandle::<Script>::from_handle(FactoryBase::<Factory>::new_script(
            factory as *mut FactoryBase<Factory>,
            DirectHandleUndefinedString::from_direct_handle(source),
            ScriptEventType::Create,
        ));
        rt::scoped!(UnoptimizedCompileState, state = UnoptimizedCompileState::new());
        rt::object!(reusable_state = ReusableUnoptimizedCompileState::construct(isolate));
        let flags = UnoptimizedCompileFlags::for_script_compile(isolate, script.deref());
        rt::object!(info = ParseInfo::construct(isolate, flags, &raw mut state, reusable_state));
        // We don't assert that parsing succeeded or that it failed; currently the
        // error is not detected inside lazy functions, but it might be in the future.
        parse_program(info, script, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::from_move(true));
    }
}

pub static PRE_PARSER_TEST_REGRESS753896_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_regress753896_test_test_info() {
    *PRE_PARSER_TEST_REGRESS753896_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestRegress753896Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress753896".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    778,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                778,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                778,
            ),
            UniquePtrPreParserTestRegress753896Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestRegress753896Test>>(
                    TestFactoryImplVtable::<PreParserTestRegress753896Test>::new_pre_parser_test_regress753896_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTestRegress753896Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_REGRESS753896_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for
        // https://bugs.chromium.org/p/chromium/issues/detail?id=753896. Should not
        // crash.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
        type_info: std::ptr::null(),
        slots: PreParserTestRegress753896TestVtable {
            destroy: PreParserTestRegress753896Test::destroy,
            delete: |p0| unsafe {
                PreParserTestRegress753896Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PreParserTestRegress753896Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestTopLevelArrowFunctionsTest {
    pub base: PreParserTest,
}

impl PreParserTestTopLevelArrowFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut isolate = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        let _scope = rt::scoped(HandleScope::new(isolate));
        MaybeLocal::<Value>::to_local_checked(&mut WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            TEST_BODY_SOURCE.p() as *const i8,
        ));
        let is_compiled =
            PreParserTestTopLevelArrowFunctionsTestTestBodyClosure { this_: this, isolate: &raw mut isolate };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"a".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"b".as_ptr()
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"b\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"c".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"d".as_ptr()
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"d\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"e".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"e\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"f".as_ptr()
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"f\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"g".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        827,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"g\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"h".as_ptr()
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"h\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"i".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        829,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"i\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"g()".as_ptr()
                        )
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        830,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"g()\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"h()".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        831,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"h()\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        PreParserTestTopLevelArrowFunctionsTestTestBodyClosure::call(
                            &raw const is_compiled,
                            c"i()".as_ptr()
                        )
                    ),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        832,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"i()\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_top_level_arrow_functions_test_test_info() {
    *PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestTopLevelArrowFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TopLevelArrowFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    798,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                798,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                798,
            ),
            UniquePtrPreParserTestTopLevelArrowFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestTopLevelArrowFunctionsTest>>(TestFactoryImplVtable::<PreParserTestTopLevelArrowFunctionsTest>::new_pre_parser_test_top_level_arrow_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 411]> = rt::Const::new(rt::chars(b"\n    var a = () => { return 4; };\n    var b = (() => { return 4; });\n    var c = x => x + 2;\n    var d = (x => x + 2);\n    var e = (x, y, z) => x + y + z;\n    var f = ((x, y, z) => x + y + z);\n    // Functions declared within default parameters are also top-level.\n    var g = (x = (y => y * 2)) => { return x; };\n    var h = ((x = y => y * 2) => { return x; });\n    var i = (x = (y) => 0) => { return x; };\n  "));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestTopLevelArrowFunctionsTestTestBodyClosure {
    pub this_: *mut PreParserTestTopLevelArrowFunctionsTest,
    pub isolate: *mut *mut Isolate,
}

impl PreParserTestTopLevelArrowFunctionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> bool {
        let v = MaybeLocal::<Value>::to_local_checked(&mut WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::try_run_js(
            (*this).this_
                as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            name,
        ));
        let o = Utils::open_direct_handle_data(Local::<Value>::deref(&raw const v) as *const Data);
        let f = cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(o);
        let shared = DirectHandle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(f.arrow().arrow().arrow()),
            *(*this).isolate,
        );
        SharedFunctionInfo::is_compiled(shared.arrow().arrow().arrow())
    }
}

impl PreParserTestTopLevelArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_TOP_LEVEL_ARROW_FUNCTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
    type_info: std::ptr::null(),
    slots: PreParserTestTopLevelArrowFunctionsTestVtable {
        destroy: PreParserTestTopLevelArrowFunctionsTest::destroy,
        delete: |p0| unsafe {
            PreParserTestTopLevelArrowFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PreParserTestTopLevelArrowFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestProducingAndConsumingByteDataTest {
    pub base: PreParserTest,
}

impl PreParserTestProducingAndConsumingByteDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(zone = Zone::construct(Isolate::allocator(isolate), c"TestBody".as_ptr()));
        rt::scoped!(VectorWasmType, buffer = VectorWasmType::new());
        let mut bytes = PreparseDataBuilderByteData::new();
        PreparseDataBuilderByteData::start(&raw mut bytes, &raw mut buffer);
        PreparseDataBuilderByteData::reserve(&raw mut bytes, 32);
        PreparseDataBuilderByteData::reserve(&raw mut bytes, 32);
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(&raw const buffer), 32);
        rt::check!(_cmp, v8_fatal, c"buffer.size() == 32");
        let buffer_size: i32 = 64;
        PreparseDataBuilderByteData::reserve(&raw mut bytes, buffer_size as usize);
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(&raw const buffer), buffer_size);
        rt::check!(_cmp, v8_fatal, c"buffer.size() == kBufferSize");
        PreparseDataBuilderByteData::write_varint32(&raw mut bytes, 1983);
        PreparseDataBuilderByteData::write_varint32(&raw mut bytes, 2147483647);
        PreparseDataBuilderByteData::write_uint8(&raw mut bytes, 4);
        PreparseDataBuilderByteData::write_uint8(&raw mut bytes, 255);
        PreparseDataBuilderByteData::write_varint32(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_uint8(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_uint8(&raw mut bytes, 100);
        // Write quarter bytes between uint8s and uint32s to verify they're stored
        // correctly.
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 3);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 2);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 1);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_uint8(&raw mut bytes, 50);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 1);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 2);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 3);
        PreparseDataBuilderByteData::write_varint32(&raw mut bytes, 50);
        // End with a lonely quarter.
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 0);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 1);
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 2);
        PreparseDataBuilderByteData::write_varint32(&raw mut bytes, 0xff);
        // End with a lonely quarter.
        PreparseDataBuilderByteData::write_quarter(&raw mut bytes, 2);
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(&raw const buffer), 64);
        rt::check!(_cmp, v8_fatal, c"buffer.size() == 64");
        let data_size: i32 = 21;
        check_eq!(PreparseDataBuilderByteData::length(&raw const bytes), data_size, c"bytes.length() == kDataSize");
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(&raw const buffer), buffer_size);
        rt::check!(_cmp, v8_fatal, c"buffer.size() == kBufferSize");
        // Copy buffer for sanity checks later-on.
        rt::object!(copied_buffer = VectorWasmType::construct_copy_vector(&raw const buffer));
        // Move the data from the temporary buffer into the zone for later
        // serialization.
        PreparseDataBuilderByteData::finalize(&raw mut bytes, zone);
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(&raw const buffer), 0);
        rt::check!(_cmp, v8_fatal, c"buffer.size() == 0");
        let _cmp = cmp_eq_impl_13::<usize, i32>(VectorWasmType::size(copied_buffer), buffer_size);
        rt::check!(_cmp, v8_fatal, c"copied_buffer.size() == kBufferSize");
        // Serialize as a ZoneConsumedPreparseData, and read back data.
        let data_in_zone = PreparseDataBuilderByteData::copy_to_zone(&raw mut bytes, zone, 0);
        let mut bytes_for_reading = BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::new();
        let wrapper = ZoneVectorWrapper::with_data(ZonePreparseData::byte_data(data_in_zone));
        ReadingScope::<ZoneVectorWrapper>::with_consumed_data(&raw mut bytes_for_reading, wrapper);
        check_eq!(
            (*ZoneVectorWrapper::arrow(&raw const wrapper)).data_length(),
            data_size,
            c"wrapper->data_length() == kDataSize"
        );
        for i in 0..data_size {
            let _cmp = cmp_eq_impl_2(
                *VectorWasmType::at(copied_buffer, i as usize),
                (*ZoneVectorWrapper::arrow(&raw const wrapper)).get(i),
            );
            rt::check!(_cmp, v8_fatal, c"copied_buffer.at(i) == wrapper->get(i)");
        }
        check_eq!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32(&raw mut bytes_for_reading),
            1983,
            c"bytes_for_reading.ReadVarint32() == 1983"
        );
        check_eq!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32(&raw mut bytes_for_reading),
            i32::MAX,
            c"bytes_for_reading.ReadVarint32() == 2147483647"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8(&raw mut bytes_for_reading),
            4,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8(&raw mut bytes_for_reading),
            255,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 255");
        check_eq!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32(&raw mut bytes_for_reading),
            0,
            c"bytes_for_reading.ReadVarint32() == 0"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8(&raw mut bytes_for_reading),
            100,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_uint8(&raw mut bytes_for_reading),
            50,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        check_eq!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32(&raw mut bytes_for_reading),
            50,
            c"bytes_for_reading.ReadVarint32() == 50"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        check_eq!(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_varint32(&raw mut bytes_for_reading),
            0xff,
            c"bytes_for_reading.ReadVarint32() == 0xff"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        check!(
            !BaseConsumedPreparseDataByteData::<ZoneVectorWrapper>::has_remaining_bytes(
                &raw const bytes_for_reading,
                1
            ),
            c"!bytes_for_reading.HasRemainingBytes(1)"
        );
        // Serialize as an OnHeapConsumedPreparseData, and read back data.
        let data_on_heap = DirectHandle::<PreparseData>::from_handle(PreparseDataBuilderByteData::copy_to_heap(
            &raw mut bytes,
            isolate,
            0,
        ));
        check_eq!(
            PreparseData::data_length(data_on_heap.arrow().arrow().arrow()),
            data_size,
            c"data_on_heap->data_length() == kDataSize"
        );
        check_eq!(
            PreparseData::children_length(data_on_heap.arrow().arrow().arrow()),
            0,
            c"data_on_heap->children_length() == 0"
        );
        let mut bytes_for_reading = BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::new();
        ReadingScope::<Tagged<PreparseData>>::with_consumed_data(&raw mut bytes_for_reading, data_on_heap.deref());
        for i in 0..data_size {
            let _cmp = cmp_eq_impl_2(
                *VectorWasmType::index(copied_buffer, i as usize),
                PreparseData::get(data_on_heap.arrow().arrow().arrow(), i),
            );
            rt::check!(_cmp, v8_fatal, c"copied_buffer[i] == data_on_heap->get(i)");
        }
        check_eq!(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32(&raw mut bytes_for_reading),
            1983,
            c"bytes_for_reading.ReadVarint32() == 1983"
        );
        check_eq!(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32(&raw mut bytes_for_reading),
            i32::MAX,
            c"bytes_for_reading.ReadVarint32() == 2147483647"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8(&raw mut bytes_for_reading),
            4,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8(&raw mut bytes_for_reading),
            255,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 255");
        check_eq!(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32(&raw mut bytes_for_reading),
            0,
            c"bytes_for_reading.ReadVarint32() == 0"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8(&raw mut bytes_for_reading),
            100,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_uint8(&raw mut bytes_for_reading),
            50,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            3,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 3");
        check_eq!(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32(&raw mut bytes_for_reading),
            50,
            c"bytes_for_reading.ReadVarint32() == 50"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        check_eq!(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_varint32(&raw mut bytes_for_reading),
            0xff,
            c"bytes_for_reading.ReadVarint32() == 0xff"
        );
        let _cmp = cmp_eq_impl_u8_3(
            BaseConsumedPreparseDataByteData::<Tagged<PreparseData>>::read_quarter(&raw mut bytes_for_reading),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        check!(!bytes_for_reading.has_remaining_bytes(1), c"!bytes_for_reading.HasRemainingBytes(1)");
    }
}

pub static PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_producing_and_consuming_byte_data_test_test_info() {
    *PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestProducingAndConsumingByteDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProducingAndConsumingByteData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    835,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                835,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                835,
            ),
            UniquePtrPreParserTestProducingAndConsumingByteDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestProducingAndConsumingByteDataTest>>(TestFactoryImplVtable::<PreParserTestProducingAndConsumingByteDataTest>::new_pre_parser_test_producing_and_consuming_byte_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTestProducingAndConsumingByteDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_PRODUCING_AND_CONSUMING_BYTE_DATA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
    type_info: std::ptr::null(),
    slots: PreParserTestProducingAndConsumingByteDataTestVtable {
        destroy: PreParserTestProducingAndConsumingByteDataTest::destroy,
        delete: |p0| unsafe {
            PreParserTestProducingAndConsumingByteDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PreParserTestProducingAndConsumingByteDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTestDefaultExpressionIsNotThisTest {
    pub base: PreParserTest,
}

impl PreParserTestDefaultExpressionIsNotThisTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_pre_parser_test_default_expression_is_not_this_test_test_info() {
    *PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPreParserTestDefaultExpressionIsNotThisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultExpressionIsNotThis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1010,
                );
                t_2.live()
            },
            get_type_id_pre_parser_test(),
            SuiteApiResolver::<PreParserTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                1010,
            ),
            SuiteApiResolver::<PreParserTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                1010,
            ),
            UniquePtrPreParserTestDefaultExpressionIsNotThisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PreParserTestDefaultExpressionIsNotThisTest>>(TestFactoryImplVtable::<PreParserTestDefaultExpressionIsNotThisTest>::new_pre_parser_test_default_expression_is_not_this_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTestDefaultExpressionIsNotThisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PreParserTest::construct(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PRE_PARSER_TEST_DEFAULT_EXPRESSION_IS_NOT_THIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PreParserTest::destroy(this as *mut PreParserTest); }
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
    type_info: std::ptr::null(),
    slots: PreParserTestDefaultExpressionIsNotThisTestVtable {
        destroy: PreParserTestDefaultExpressionIsNotThisTest::destroy,
        delete: |p0| unsafe {
            PreParserTestDefaultExpressionIsNotThisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PreParserTestDefaultExpressionIsNotThisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
