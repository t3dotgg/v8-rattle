// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/preparser-unittest.cc

use crate::imports::stdout;
use crate::include::v8_data::Data;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1cb9_bd3a43a87a8f1cb9, __Cr_unique_ptr_3585_13585, make_unique_T_712, unique_ptr_3ce1,
    unique_ptr_4bd4, unique_ptr_d61d, unique_ptr_f0f3,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::opaque::ReportStatisticsModeTag;
use crate::src::api::api::Utils;
use crate::src::ast::ast::FunctionLiteral;
use crate::src::ast::scopes::Scope;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_i32_T_443_fb101,
};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::unique_array::UniqueArray;
use crate::src::common::globals::script_event_type;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Union_String__Undefined, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{PreparseData, SharedFunctionInfo, UncompiledDataWithPreparseData};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::parsing::parse_info::{
    ParseInfo, ReusableUnoptimizedCompileState, UnoptimizedCompileFlags, UnoptimizedCompileState,
};
use crate::src::parsing::parsing::{ParseFunction, ParseProgram};
use crate::src::parsing::preparse_data::{ConsumedPreparseData, PreparseDataBuilder_ByteData};
use crate::src::parsing::preparse_data_impl::{
    BaseConsumedPreparseData_ByteData, BaseConsumedPreparseData_ByteData_ReadingScope, ZonePreparseData,
    ZoneVectorWrapper,
};
use crate::src::parsing::preparser::PreParserExpression;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_u8_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PreParserTest;
use crate::test_::unittests::parser::scope_test_helper::ScopeTestHelper;
use crate::test_::unittests::parser::unicode_helpers::Utf8LengthHelper;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub type SkipTests = u32;
pub const DONT_SKIP: SkipTests = 0;
/// Skip if the test function declares itself strict, otherwise don't skip.
pub const SKIP_STRICT_FUNCTION: SkipTests = 1;
/// Skip if there's a "use strict" directive above the test.
pub const SKIP_STRICT_OUTER: SkipTests = 1 << 1;
pub const SKIP_ARROW: SkipTests = 1 << 2;
pub const SKIP_STRICT: SkipTests = SKIP_STRICT_FUNCTION | SKIP_STRICT_OUTER;

pub type PreciseMaybeAssigned = i32;
pub mod precise_maybe_assigned {
    pub const YES: i32 = 0;
    pub const NO: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest {
    pub base: WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_vtable {
    pub destroy: unsafe fn(*mut PreParserTest),
    pub delete: unsafe fn(*mut PreParserTest),
    pub SetUp: unsafe fn(*mut PreParserTest),
    pub TearDown: unsafe fn(*mut PreParserTest),
    pub TestBody: unsafe fn(*mut PreParserTest),
    pub Setup: unsafe fn(*mut PreParserTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_VTABLE: rt::Const<(rt::VTable<PreParserTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_vtable {
        destroy: PreParserTest::dtor,
        delete: |p0| unsafe {
            PreParserTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_dtor_fe459(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::internal_ctor_9bc85(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) = &raw const PreParserTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_LazyFunctionLength_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_LazyFunctionLength_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test),
    pub delete: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test),
    pub Setup: unsafe fn(*mut PreParserTest_LazyFunctionLength_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_LazyFunctionLength_Test_VTABLE: rt::Const<(
    rt::VTable<PreParserTest_LazyFunctionLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_LazyFunctionLength_Test_vtable {
        destroy: PreParserTest_LazyFunctionLength_Test::dtor,
        delete: |p0| unsafe {
            PreParserTest_LazyFunctionLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PreParserTest_LazyFunctionLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest_LazyFunctionLength_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_LazyFunctionLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let script_source: *const i8 = c"function lazy(a, b, c) { } lazy".as_ptr();
        let lazy_function =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
                WithContextMixin<TestWithIsolate>,
            >::RunJS::<JSFunction, WithDefaultPlatformMixin<Test>, 0>(
                this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
                script_source,
            ));
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(lazy_function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
        );
        let _cmp = base_CmpEQImpl_i32_T_443_fb101(
            3,
            SharedFunctionInfo::length(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"3 == shared->length()");
        let length = DirectHandle::<Smi>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
            WithContextMixin<TestWithIsolate>,
        >::RunJS::<Smi, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>,
            c"lazy.length".as_ptr(),
        ));
        let mut value: i32 = 0;
        rt::check!(
            Object::ToInt32(
                Tagged_Object::new_TaggedImpl_1_usize(length.internal_op_deref_const_d0b72().base),
                &raw mut value
            ),
            V8_Fatal,
            c"Object::ToInt32(*length, &value)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, value);
        rt::check!(_cmp, V8_Fatal, c"3 == value");
    }
}

pub static PreParserTest_LazyFunctionLength_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_LazyFunctionLength_Test_test_info_() {
    *PreParserTest_LazyFunctionLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazyFunctionLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PreParserTest(),
            SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_f0f3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<PreParserTest_LazyFunctionLength_Test>>(TestFactoryImpl::<
                        PreParserTest_LazyFunctionLength_Test,
                    >::internal_new_c7372(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTest_LazyFunctionLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_PreParserScopeAnalysis_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_PreParserScopeAnalysis_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test),
    pub delete: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test),
    pub Setup: unsafe fn(*mut PreParserTest_PreParserScopeAnalysis_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_PreParserScopeAnalysis_Test_VTABLE: rt::Const<(
    rt::VTable<PreParserTest_PreParserScopeAnalysis_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_PreParserScopeAnalysis_Test_vtable {
        destroy: PreParserTest_PreParserScopeAnalysis_Test::dtor,
        delete: |p0| unsafe {
            PreParserTest_PreParserScopeAnalysis_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PreParserTest_PreParserScopeAnalysis_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest_PreParserScopeAnalysis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_PreParserScopeAnalysis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        // Normal case (test function at the laziness boundary):
        // Arrow functions (they can never be at the laziness boundary):
        // Repeat the above mentioned cases with global 'use strict'
        // ... and with the test function declaring itself strict:
        // Methods containing skippable functions.
        // Corner case: function expression with name "arguments".
        // FIXME(marja): Generators and async functions
        let mut outers: [PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer; 11] = [PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"function test(%s) { %s function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"var test2 = function test(%s) { %s function skippable() { } }; test2".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"function test() { (%s) => { %s }; function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: false, arrow: true }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"'use strict'; function test(%s) { %s function skippable() { } } test;".as_ptr(), strict_outer: true, strict_test_function: false, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"'use strict'; var test2 = function test(%s) { %s \nfunction skippable() { } }; test2".as_ptr(), strict_outer: true, strict_test_function: false, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"'use strict'; function test() { (%s) => { %s };\nfunction skippable() { } } test;".as_ptr(), strict_outer: true, strict_test_function: false, arrow: true }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"function test(%s) { 'use strict'; %s function skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: true, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"var test2 = function test(%s) { 'use strict'; %s \nfunction skippable() { } }; test2".as_ptr(), strict_outer: false, strict_test_function: true, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"function test() { 'use strict'; (%s) => { %s };\nfunction skippable() { } } test;".as_ptr(), strict_outer: false, strict_test_function: true, arrow: true }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"function get_method() {\n  class MyClass { test_method(%s) { %s function skippable() { } } }\n  var o = new MyClass(); return o.test_method;\n}\nget_method();".as_ptr(), strict_outer: true, strict_test_function: true, arrow: false }, PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer { code: c"var test = function arguments(%s) { %s function skippable() { } };\ntest;\n".as_ptr(), strict_outer: false, strict_test_function: false, arrow: false }];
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
        rt::local!(inners, [PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner; 369]);
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var1;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(1) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var1 = 5;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(2) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) {}".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(3) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function f1() {}".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(4) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"test;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(5) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"test2;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(6) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(7) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1; var1 = 5;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(8) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"if (true) { var var1; }".as_ptr(),
                DONT_SKIP,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(9) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { var var1; var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(10) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1; function f() { var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(11) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; var1 = 5; function f() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(12) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; function f() { var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(13) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"function f1() { f2(); } function f2() {}".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(14) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(15) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1; var1 = 5;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(16) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { let var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(17) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { let var1; var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(18) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1; function f() { var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(19) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1; var1 = 5; function f() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(20) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1; function f() { var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(21) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"const var1 = 5;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(22) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { const var1 = 5; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(23) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const var1 = 5; function f() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(24) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function f1() { let var2; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(25) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = function f1() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(26) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = function f1() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(27) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const var1 = function f1() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(28) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = function() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(29) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = function() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(30) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const var1 = function() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(31) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function *f1() { let var2; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(32) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = function *f1() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(33) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = function*() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(34) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"async function f1() { let var2; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(35) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = async function f1() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(36) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1 = async function() { let var2; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(37) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1; var var1;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(38) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1; var var1; var1 = 5;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(39) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; if (true) { var var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(40) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { var var1; var var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(41) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; if (true) { var var1; var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(42) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { var var1; var var1; var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(43) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; var var1; function f() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(44) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; var var1; function f() { var1 = 5; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(45) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; if (true) { var var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(46) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; if (true) { let var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(47) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1; if (true) { let var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(48) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; if (true) { const var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(49) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const var1 = 0; if (true) { const var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(50) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { if (true) { function f() { var var1 = 5; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(51) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"arguments;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(52) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"arguments = 5;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(53) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { arguments; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(54) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(55) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"() => { arguments; };".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(56) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2, var3".as_ptr(),
                c"arguments;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(57) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2, var3".as_ptr(),
                c"arguments = 5;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(58) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2, var3".as_ptr(),
                c"() => { arguments; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(59) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2, var3".as_ptr(),
                c"() => { arguments = 5; };".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(60) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"this;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(61) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { this; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(62) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"() => { this; };".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(63) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"var arguments;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(64) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"var arguments; arguments = 5;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(65) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"if (true) { var arguments; }".as_ptr(),
                SKIP_STRICT,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(66) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { var arguments; arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(67) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"var arguments; function f() { arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(68) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"var arguments; arguments = 5; function f() { arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(69) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"var arguments; function f() { arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(70) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"let arguments;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(71) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"let arguments; arguments = 5;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(72) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { let arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(73) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { let arguments; arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(74) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"let arguments; function f() { arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(75) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"let arguments; arguments = 5; function f() { arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(76) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"let arguments; function f() { arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(77) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"const arguments = 5;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(78) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { const arguments = 5; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(79) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"const arguments = 5; function f() { arguments; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(80) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(81) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(82) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(83) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var [var1, ...var2] = [1, 2, 3];".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(84) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(85) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(86) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(87) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(88) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(89) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(90) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let [var1, ...var2] = [1, 2, 3];".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(91) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(92) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(93) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(94) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"const [var1, var2] = [1, 2];".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(95) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const [var1, var2, [var3, var4]] = [1, 2, [3, 4]];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(96) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const [{var1: var2}, {var3: var4}] = [{var1: 1}, {var3: 2}];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(97) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const [var1, ...var2] = [1, 2, 3];".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(98) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const {var1: var2, var3: var4} = {var1: 1, var3: 2};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(99) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const {var1: var2, var3: {var4: var5}} = {var1: 1, var3: {var4: 2}};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(100) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const {var1: var2, var3: [var4, var5]} = {var1: 1, var3: [2, 3]};".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(101) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(102) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(103) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(104) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(105) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const [var1 = 1, var2 = 2] = [1, 2]; function f() { var1; var2; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(106) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const {var1 = 1, var2: var3 = 2} = {}; function f() { var1; var3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(107) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"test;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(108) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function f1() { f1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(109) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"function f1() { function f2() { f1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(110) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"function arguments() {}".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(111) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"function f1() {} function f1() {}".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(112) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var f1; function f1() {}".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(113) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"test = 3;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(114) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function f1() { f1 = 3; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(115) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"function f1() { f1; } f1 = 3;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(116) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"function arguments() {} arguments = 8;".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(117) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"function f1() {} f1 = 3; function f1() {}".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(118) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1; eval('');".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(119) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1; function f1() { eval(''); }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(120) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1; eval('');".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(121) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"let var1; function f1() { eval(''); }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(122) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"const var1 = 10; eval('');".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(123) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"const var1 = 10; function f1() { eval(''); }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(124) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 = 0; var1 < 10; ++var1) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(125) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 = 0; var1 < 10; ++var1) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(126) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 = 0; var1 < 10; ++var1) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(127) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(128) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(129) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 = 0; var1 < 10; ++var1) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(130) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(131) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(132) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (let var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(133) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (const var1 of [1, 2]) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(134) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var1 of [1, 2]) { var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(135) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 of [1, 2]) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(136) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 of [1, 2]) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(137) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 of [1, 2]) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(138) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 of [1, 2]) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(139) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 of [1, 2]) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(140) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 of [1, 2]) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(141) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 of [1, 2]) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(142) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 of [1, 2]) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(143) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 of [1, 2]) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(144) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 of [1, 2]) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(145) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 of [1, 2]) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(146) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(147) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(148) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(149) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 of [1, 2]) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(150) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(151) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(152) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (let var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(153) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (const var1 in {a: 6}) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(154) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"for (var1 in {a: 6}) { var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(155) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 in {a: 6}) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(156) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 in {a: 6}) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(157) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 in {a: 6}) { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(158) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 in {a: 6}) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(159) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 in {a: 6}) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(160) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 in {a: 6}) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(161) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 in {a: 6}) { var1 = 0; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(162) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 in {a: 6}) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(163) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 in {a: 6}) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(164) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 in {a: 6}) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(165) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 in {a: 6}) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(166) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(167) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(168) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(169) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(170) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(171) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(172) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(173) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const var1 in {a: 6}) { function foo() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(174) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for ([var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(175) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(176) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(177) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const [var1, var2] of [[1, 1], [2, 2]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(178) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for ([var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(179) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(180) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(181) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const [var1, var2] of [[1, 1], [2, 2]]) { var2 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(182) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for ([var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(183) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (var [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(184) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(185) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (const [var1, var2] of [[1, 1], [2, 2]]) { () => { var2 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(186) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(187) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(188) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var2; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(189) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1; var2; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(190) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1 = 0; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(191) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var2 = 0; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(192) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1 = 0; var2 = 0; }] of [[1]]) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(193) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(194) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(195) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(196) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(197) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var2 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(198) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { }] of [[1]]) { function f() { var1 = 0; var2 = 0; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(199) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(200) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(201) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var1; }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(202) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(203) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(204) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"for (let [var1, var2 = function() { var2; }] of [[1]]) { function f() { var1; var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(205) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for ( ; var1 < 2; ++var1) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(206) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for ( ; var1 < 2; ++var1) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(207) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for ( ; var1 > 2; ) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(208) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(209) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for ( ; var1 > 2; ) { function foo() { var1 = 6; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(210) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for(var1; var1 < 2; ++var1) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(211) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for (var1; var1 < 2; ++var1) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(212) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for (var1; var1 > 2; ) { }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(213) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(214) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var var1 = 0; for (var1; var1 > 2; ) { function foo() { var1 = 6; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(215) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { function f1() {} }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(216) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { function f1() {} function f1() {} }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(217) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { if (true) { function f1() {} } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(218) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { if (true) { function f1() {} function f1() {} } }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(219) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} f1 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(220) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} function foo() { f1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(221) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} } function foo() { f1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(222) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { function f1() {} function f1() {} function foo() { f1; } }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(223) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { function f1() {} function f1() {} } function foo() { f1; }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(224) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { if (true) { function f1() {} } function foo() { f1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(225) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_SkipTests(
                c"if (true) { if (true) { function f1() {} function f1() {} } function foo() { f1; } }".as_ptr(),
                SKIP_STRICT,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(226) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} f1 = 3; function foo() { f1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(227) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} f1 = 3; } function foo() { f1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(228) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var f1 = 1; if (true) { function f1() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(229) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"var f1 = 1; if (true) { function f1() {} } function foo() { f1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(230) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { function f1() {} function f2() { f1(); } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(231) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"if (true) { function *f1() {} }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(232) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"if (true) { async function f1() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(233) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { if (true) { function var1() {} } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(234) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1".as_ptr(),
                rt::EMPTY.as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(235) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1".as_ptr(),
                c"var1;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(236) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1".as_ptr(),
                c"var1 = 9;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(237) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1".as_ptr(),
                c"function f1() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(238) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1".as_ptr(),
                c"function f1() { var1 = 9; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(239) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                rt::EMPTY.as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(240) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"var2;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(241) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"var2 = 9;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(242) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"function f1() { var2; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(243) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"function f1() { var2 = 9; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(244) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"var1;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(245) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"var1 = 9;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(246) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"function f1() { var1; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(247) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"function f1() { var1 = 9; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(248) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var1".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT | SKIP_ARROW,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(249) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var1".as_ptr(),
                c"var1;".as_ptr(),
                SKIP_STRICT | SKIP_ARROW,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(250) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var1".as_ptr(),
                c"var1 = 9;".as_ptr(),
                SKIP_STRICT | SKIP_ARROW,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(251) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var1".as_ptr(),
                c"function f1() { var1; }".as_ptr(),
                SKIP_STRICT | SKIP_ARROW,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(252) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var1".as_ptr(),
                c"function f1() { var1 = 9; }".as_ptr(),
                SKIP_STRICT | SKIP_ARROW,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(253) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"...var2".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(254) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"...var2".as_ptr(),
                c"var2;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(255) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"...var2".as_ptr(),
                c"var2 = 9;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(256) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"...var2".as_ptr(),
                c"function f1() { var2; }".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(257) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"...var2".as_ptr(),
                c"function f1() { var2 = 9; }".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(258) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...var2".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(259) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...var2".as_ptr(),
                c"var2;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(260) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...var2".as_ptr(),
                c"var2 = 9;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(261) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...var2".as_ptr(),
                c"function f1() { var2; }".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(262) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...var2".as_ptr(),
                c"function f1() { var2 = 9; }".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(263) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1 = 3".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(264) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2 = var1".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(265) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2 = 4, ...var3".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(266) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(267) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(268) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(269) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(270) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(271) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1]".as_ptr(),
                c"var1;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(272) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"var1;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(273) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"name1;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(274) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1}".as_ptr(),
                c"var1;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(275) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1]".as_ptr(),
                c"var1 = 16;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(276) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"var1 = 16;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(277) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"name1 = 16;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(278) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1}".as_ptr(),
                c"var1 = 16;".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(279) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1]".as_ptr(),
                c"() => { var1; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(280) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"() => { var1; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(281) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1}".as_ptr(),
                c"() => { name1; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(282) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1}".as_ptr(),
                c"() => { var1; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(283) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1, var2, var3]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(284) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(285) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1, var2, var3}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(286) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1, var2, var3]".as_ptr(),
                c"() => { var2 = 16;};".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(287) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
                c"() => { var2 = 16;};".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(288) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{name1: var1, name2: var2, name3: var3}".as_ptr(),
                c"() => { name2 = 16;};".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(289) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1, var2, var3}".as_ptr(),
                c"() => { var2 = 16;};".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(290) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1, [var2, var3], {var4, name5: [var5, var6]}]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(291) = PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(c"var1, [var2], var3 = 24, [var4, var5] = [2, 4], var6, {var7}, var8, {name9: var9, name10: var10}, ...var11".as_ptr(), rt::EMPTY.as_ptr(), SKIP_STRICT_FUNCTION);
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(292) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1 = {} = {}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(293) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...[var2]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(294) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...[var2]".as_ptr(),
                c"() => { var2; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(295) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...{0: var2}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(296) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...{0: var2}".as_ptr(),
                c"() => { var2; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(297) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...[]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(298) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...{}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(299) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...[var2, var3]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(300) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, ...{0: var2, 1: var3}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(301) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1, var2] = [2, 4]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(302) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1, var2} = {var1: 3, var2: 3}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(303) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1 = 4, var2 = var1]".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(304) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1 = 4, var2 = var1}".as_ptr(),
                rt::EMPTY.as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(305) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr(
                c"var1, var2".as_ptr(),
                c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(306) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"[var1, var2]".as_ptr(),
                c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(307) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"{var1, var2}".as_ptr(),
                c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(308) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2, ...var3".as_ptr(),
                c"var var3 = 16; () => { var3 = 17; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(309) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1, var2 = var1".as_ptr(),
                c"var var1 = 16; () => { var1 = 17; };".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(310) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"var1, var2".as_ptr(),
                c"for (;;) { function var1() { } }".as_ptr(),
                DONT_SKIP,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(311) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"var1, var2 = eval(''), var3".as_ptr(),
                c"let var4 = 0;".as_ptr(),
                SKIP_STRICT_FUNCTION,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(312) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"var1, var2 = eval(''), var3 = eval('')".as_ptr(),
                c"let var4 = 0;".as_ptr(),
                SKIP_STRICT_FUNCTION,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(313) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests_PreciseMaybeAssigned(
                c"var1, var2 = (var3, var4 = eval(''), var5) => { let var6; }, var7".as_ptr(),
                c"let var8 = 0;".as_ptr(),
                SKIP_STRICT_FUNCTION,
                precise_maybe_assigned::NO,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(314) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_i8_ptr_i8_ptr_SkipTests(
                c"var1 = 1, var2 = 2".as_ptr(),
                c"eval('');".as_ptr(),
                SKIP_STRICT_FUNCTION,
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(315) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"try { } catch(var1) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(316) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"try { } catch(var1) { var1; }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(317) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { var1 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(318) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { function f() { var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(319) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { function f() { var1 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(320) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch({var1, var2}) { function f() { var1 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(321) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch([var1, var2]) { function f() { var1 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(322) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch({var1 = 1, var2: var3 = 2}) { function f() { var1; var3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(323) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch([var1 = 1, var2 = 2]) { function f() { var1; var2; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(324) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"try { } catch({}) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(325) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"try { } catch([]) { }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(326) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { var var1 = 3; }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(327) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"try { } catch(var1) { var var1 = 3; function f() { var1 = 3; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(328) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"class MyClass {}".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(329) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var1 = class MyClass {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(330) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1 = class MyClass {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(331) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1 = class MyClass {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(332) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"const var1 = class MyClass {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(333) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"var var1 = class {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(334) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"let var1 = class {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(335) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"const var1 = class {};".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(336) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { constructor() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(337) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { constructor() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(338) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { constructor() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(339) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { constructor() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(340) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"class MyClass { m() {} }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(341) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { m() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(342) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { m() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(343) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(344) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"class MyClass { static m() {} }".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(345) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { static m() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(346) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { static m() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(347) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass { static m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(348) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyBase {} class MyClass extends MyBase {}".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(349) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { constructor() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(350) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { constructor() { super(); } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(351) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { constructor() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(352) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { constructor() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(353) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { constructor() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(354) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { m() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(355) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { m() { super.foo; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(356) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { m() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(357) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { m() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(358) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(359) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { static m() {} }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(360) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { static m() { super.foo; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(361) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { static m() { var var1; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(362) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { static m() { var var1 = 11; } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(363) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class MyClass extends MyBase { static m() { var var1; function foo() { var1 = 11; } } }".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(364) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"class X { ['bar'] = 1; }; new X;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(365) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class X { static ['foo'] = 2; }; new X;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(366) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"class X { ['bar'] = 1; static ['foo'] = 2; }; new X;".as_ptr(),
            );
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(367) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(c"class X { #x = 1 }; new X;".as_ptr());
        *(inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).add(368) =
            PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new(
                c"function t() { return class { #x = 1 }; } new t();".as_ptr(),
            );
        let _inners = rt::guard(inners);
        let mut i: u32 = 0;
        while (i as usize) < rt::len(&raw const outers) {
            let outer =
                *(&raw mut outers as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer).offset(i as isize);
            let mut j: u32 = 0;
            while (j as usize) < rt::len(inners) {
                'next: {
                    let mut inner = PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::new_Inner_ref(
                        (inners as *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner).offset(j as isize),
                    );
                    let _inner = rt::guard(&raw mut inner);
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
                    let code_len = Utf8LengthHelper(code);
                    let params_len = Utf8LengthHelper(inner.params);
                    let source_len = Utf8LengthHelper(inner.source);
                    let len = code_len.wrapping_add(params_len).wrapping_add(source_len);
                    let mut program = rt::room!(UniqueArray<i8>);
                    <UniqueArray<i8>>::base_NewForOverwrite_usize_e4919(&raw mut program, len.wrapping_add(1) as usize);
                    let _program = rt::guard(&raw mut program);
                    SNPrintF(
                        <UniqueArray<i8>>::base_as_span_const_05b4d(&raw const program),
                        code,
                        rt::va!(inner.params, inner.source),
                    );
                    let _scope = rt::scoped(HandleScope::new(isolate));
                    rt::local!(reusable_state, ReusableUnoptimizedCompileState);
                    ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
                    let _reusable_state = rt::guard(reusable_state);
                    let source = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
                        factory,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(<UniqueArray<i8>>::begin(
                            &raw const program,
                        )),
                    ));
                    String_::PrintOn__IO_FILE_ptr(
                        source.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        *stdout.p(),
                    );
                    rt::printf(c"\n".as_ptr(), rt::va!());
                    // Compile and run the script to get a pointer to the lazy function.
                    let v = MaybeLocal::<Value>::ToLocalChecked(&mut TestWithIsolate::TryRunJS(
                        this as *mut TestWithIsolate,
                        <UniqueArray<i8>>::begin(&raw const program),
                    ));
                    let o =
                        Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
                    let f = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    );
                    let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
                        JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                        isolate,
                    );
                    rt::check!(
                        SharedFunctionInfo::HasUncompiledDataWithPreparseData(
                            shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            IsolateForSandbox::new_Isolate(isolate)
                        ),
                        V8_Fatal,
                        c"shared->HasUncompiledDataWithPreparseData(isolate)"
                    );
                    let produced_data_on_heap = Handle::<PreparseData>::internal_new_T_Isolate_ptr_8d6f3(
                        UncompiledDataWithPreparseData::preparse_data(
                            SharedFunctionInfo::uncompiled_data_with_preparse_data(
                                shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                                IsolateForSandbox::new_Isolate(isolate),
                            )
                            .op_arrow(),
                        ),
                        isolate,
                    );
                    let mut flags =
                        UnoptimizedCompileFlags::ForFunctionCompile(isolate, shared.internal_op_deref_const_6bcd5());
                    UnoptimizedCompileFlags::set_is_lazy_compile(&raw mut flags, true);
                    // Parse the lazy function using the scope data.
                    let mut using_scope_state = UnoptimizedCompileState::new();
                    let _using_scope_state = rt::guard(&raw mut using_scope_state);
                    rt::local!(using_scope_data, ParseInfo);
                    ParseInfo::ctor(using_scope_data, isolate, flags, &raw mut using_scope_state, reusable_state);
                    let _using_scope_data = rt::guard(using_scope_data);
                    ParseInfo::set_consumed_preparse_data(
                        using_scope_data,
                        ConsumedPreparseData::For_Isolate_ptr(isolate, produced_data_on_heap),
                    );
                    rt::check!(ParseFunction(using_scope_data, shared, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(true)), V8_Fatal, c"i::parsing::ParseFunction(&using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we skipped at least one function inside that scope.
                    let scope_with_skipped_functions = FunctionLiteral::scope(ParseInfo::literal(using_scope_data));
                    rt::check!(
                        ScopeTestHelper::HasSkippedFunctionInside(scope_with_skipped_functions as *mut Scope),
                        V8_Fatal,
                        c"i::ScopeTestHelper::HasSkippedFunctionInside( scope_with_skipped_functions)"
                    );
                    // Parse the lazy function again eagerly to produce baseline data.
                    let mut not_using_scope_state = UnoptimizedCompileState::new();
                    let _not_using_scope_state = rt::guard(&raw mut not_using_scope_state);
                    rt::local!(not_using_scope_data, ParseInfo);
                    ParseInfo::ctor(
                        not_using_scope_data,
                        isolate,
                        flags,
                        &raw mut not_using_scope_state,
                        reusable_state,
                    );
                    let _not_using_scope_data = rt::guard(not_using_scope_data);
                    rt::check!(ParseFunction(not_using_scope_data, shared, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(true)), V8_Fatal, c"i::parsing::ParseFunction(&not_using_scope_data, shared, isolate, i::parsing::ReportStatisticsMode{true})");
                    // Verify that we didn't skip anything (there's no preparsed scope data,
                    // so we cannot skip).
                    let scope_without_skipped_functions =
                        FunctionLiteral::scope(ParseInfo::literal(not_using_scope_data));
                    rt::check!(
                        !ScopeTestHelper::HasSkippedFunctionInside(scope_without_skipped_functions as *mut Scope),
                        V8_Fatal,
                        c"!i::ScopeTestHelper::HasSkippedFunctionInside( scope_without_skipped_functions)"
                    );
                    // Verify that scope allocation gave the same results when parsing w/ the
                    // scope data (and skipping functions), and when parsing without.
                    ScopeTestHelper::CompareScopes(
                        scope_without_skipped_functions as *mut Scope,
                        scope_with_skipped_functions as *mut Scope,
                        inner.precise_maybe_assigned == precise_maybe_assigned::YES,
                    );
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static PreParserTest_PreParserScopeAnalysis_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_PreParserScopeAnalysis_Test_test_info_() {
    *PreParserTest_PreParserScopeAnalysis_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d61d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PreParserScopeAnalysis".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PreParserTest(),
                SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                    63,
                ),
                SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                    63,
                ),
                unique_ptr_d61d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PreParserTest_PreParserScopeAnalysis_Test>>(
                        TestFactoryImpl::<PreParserTest_PreParserScopeAnalysis_Test>::internal_new_7bdef(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PreParserTest_PreParserScopeAnalysis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_PreParserScopeAnalysis_Test_TestBody_Outer {
    pub code: *const i8,
    pub strict_outer: bool,
    pub strict_test_function: bool,
    pub arrow: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner {
    pub params: *const i8,
    pub source: *const i8,
    pub skip: SkipTests,
    pub precise_maybe_assigned: PreciseMaybeAssigned,
    pub prologue: __Cr_function_fn_d0930,
    pub epilogue: __Cr_function_fn_d0930,
}

impl rt::Destroy for PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner) {
        PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner::dtor(this)
    }
}

impl PreParserTest_PreParserScopeAnalysis_Test_TestBody_Inner {
    #[inline]
    pub unsafe fn new_Inner_ref(p1: *const Self) -> Self {
        Self {
            params: (*p1).params,
            source: (*p1).source,
            skip: (*p1).skip,
            precise_maybe_assigned: (*p1).precise_maybe_assigned,
            prologue: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).prologue),
            epilogue: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).epilogue),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_d0930::dtor(&raw mut (*this).epilogue);
        __Cr_function_fn_d0930::dtor(&raw mut (*this).prologue);
    }

    /// NOLINT
    #[inline]
    pub unsafe fn new(s: *const i8) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: precise_maybe_assigned::YES,
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_SkipTests(s: *const i8, skip: SkipTests) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip,
            precise_maybe_assigned: precise_maybe_assigned::YES,
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_SkipTests_PreciseMaybeAssigned(
        s: *const i8,
        skip: SkipTests,
        precise: PreciseMaybeAssigned,
    ) -> Self {
        Self {
            params: rt::EMPTY.as_ptr(),
            source: s,
            skip,
            precise_maybe_assigned: precise,
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr(p: *const i8, s: *const i8) -> Self {
        Self {
            params: p,
            source: s,
            skip: DONT_SKIP,
            precise_maybe_assigned: precise_maybe_assigned::YES,
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr_SkipTests(p: *const i8, s: *const i8, skip: SkipTests) -> Self {
        Self {
            params: p,
            source: s,
            skip,
            precise_maybe_assigned: precise_maybe_assigned::YES,
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }

    #[inline]
    pub unsafe fn new_i8_ptr_i8_ptr_SkipTests_PreciseMaybeAssigned(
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
            prologue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            epilogue: __Cr_function_fn_d0930::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        }
    }
}

/// Regression test for
/// https://bugs.chromium.org/p/chromium/issues/detail?id=753896. Should not
/// crash.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_Regress753896_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_Regress753896_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_Regress753896_Test),
    pub delete: unsafe fn(*mut PreParserTest_Regress753896_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_Regress753896_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_Regress753896_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_Regress753896_Test),
    pub Setup: unsafe fn(*mut PreParserTest_Regress753896_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_Regress753896_Test_VTABLE: rt::Const<(rt::VTable<PreParserTest_Regress753896_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PreParserTest_Regress753896_Test_vtable {
            destroy: PreParserTest_Regress753896_Test::dtor,
            delete: |p0| unsafe {
                PreParserTest_Regress753896_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PreParserTest_Regress753896_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PreParserTest_Regress753896_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_Regress753896_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for
        // https://bugs.chromium.org/p/chromium/issues/detail?id=753896. Should not
        // crash.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let source = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"function lazy() { let v = 0; if (true) { var v = 0; } }".as_ptr(),
                __size_: 55,
                _of: std::marker::PhantomData,
            },
        ));
        let script = DirectHandle::<Script>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewScript_DirectHandle_Union_String__Undefined_ScriptEven_db99e(
                factory as *mut FactoryBase<Factory>,
                DirectHandle_Union_String__Undefined::new_T_669::<String_>(source),
                script_event_type::kCreate,
            ),
        );
        let mut state = UnoptimizedCompileState::new();
        let _state = rt::guard(&raw mut state);
        rt::local!(reusable_state, ReusableUnoptimizedCompileState);
        ReusableUnoptimizedCompileState::ctor(reusable_state, isolate);
        let _reusable_state = rt::guard(reusable_state);
        let flags = UnoptimizedCompileFlags::ForScriptCompile(isolate, script.internal_op_deref_const_6bcd5());
        rt::local!(info, ParseInfo);
        ParseInfo::ctor(info, isolate, flags, &raw mut state, reusable_state);
        let _info = rt::guard(info);
        // We don't assert that parsing succeeded or that it failed; currently the
        // error is not detected inside lazy functions, but it might be in the future.
        ParseProgram(info, script, isolate, StrongAlias::<ReportStatisticsModeTag, bool>::base_new_T_68e01(true));
    }
}

pub static PreParserTest_Regress753896_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_Regress753896_Test_test_info_() {
    *PreParserTest_Regress753896_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bd4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress753896".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PreParserTest(),
            SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                778,
            ),
            SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                778,
            ),
            unique_ptr_4bd4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PreParserTest_Regress753896_Test>>(TestFactoryImpl::<
                    PreParserTest_Regress753896_Test,
                >::internal_new_6bae7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTest_Regress753896_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_TopLevelArrowFunctions_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_TopLevelArrowFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test),
    pub delete: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test),
    pub Setup: unsafe fn(*mut PreParserTest_TopLevelArrowFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_TopLevelArrowFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<PreParserTest_TopLevelArrowFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_TopLevelArrowFunctions_Test_vtable {
        destroy: PreParserTest_TopLevelArrowFunctions_Test::dtor,
        delete: |p0| unsafe {
            PreParserTest_TopLevelArrowFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PreParserTest_TopLevelArrowFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest_TopLevelArrowFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_TopLevelArrowFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        MaybeLocal::<Value>::ToLocalChecked(&mut TestWithIsolate::TryRunJS(
            this as *mut TestWithIsolate,
            PreParserTest_TopLevelArrowFunctions_Test_TestBody_kSource.p() as *const i8,
        ));
        let IsCompiled =
            PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda { this_: this, isolate: &raw mut isolate };
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"a".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"a\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"b".as_ptr(),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"b\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"c".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        823,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"c\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"d".as_ptr(),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"d\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"e".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"e\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"f".as_ptr(),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"f\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"g".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        827,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"g\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"h".as_ptr(),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"h\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"i".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        829,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"i\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"g()".as_ptr(),
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, basic_string<i8>);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        830,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"g()\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"h()".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, basic_string<i8>);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        831,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"h()\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda::call(
                        &raw const IsCompiled,
                        c"i()".as_ptr(),
                    ),
                ),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, basic_string<i8>);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                            __size_: 49,
                            _of: std::marker::PhantomData,
                        },
                        832,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsCompiled(\"i()\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
    }
}

pub static PreParserTest_TopLevelArrowFunctions_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_TopLevelArrowFunctions_Test_test_info_() {
    *PreParserTest_TopLevelArrowFunctions_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_3585_13585);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TopLevelArrowFunctions".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PreParserTest(),
                SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                    798,
                ),
                SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                    798,
                ),
                __Cr_unique_ptr_3585_13585::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PreParserTest_TopLevelArrowFunctions_Test>>(
                        TestFactoryImpl::<PreParserTest_TopLevelArrowFunctions_Test>::internal_new_b0ee3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PreParserTest_TopLevelArrowFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}

pub static PreParserTest_TopLevelArrowFunctions_Test_TestBody_kSource: rt::Const<[i8; 411]> = rt::Const::new(rt::chars(b"\n    var a = () => { return 4; };\n    var b = (() => { return 4; });\n    var c = x => x + 2;\n    var d = (x => x + 2);\n    var e = (x, y, z) => x + y + z;\n    var f = ((x, y, z) => x + y + z);\n    // Functions declared within default parameters are also top-level.\n    var g = (x = (y => y * 2)) => { return x; };\n    var h = ((x = y => y * 2) => { return x; });\n    var i = (x = (y) => 0) => { return x; };\n  "));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda {
    pub this_: *mut PreParserTest_TopLevelArrowFunctions_Test,
    pub isolate: *mut *mut Isolate,
}

impl PreParserTest_TopLevelArrowFunctions_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> bool {
        let v = MaybeLocal::<Value>::ToLocalChecked(&mut TestWithIsolate::TryRunJS(
            (*this).this_ as *mut TestWithIsolate,
            name,
        ));
        let o = Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const v) as *const Data, false);
        let f = internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(o, SourceLocation::CurrentIfDebug());
        let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(
            JSFunction::shared(f.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            *(*this).isolate,
        );
        SharedFunctionInfo::is_compiled(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_ProducingAndConsumingByteData_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_ProducingAndConsumingByteData_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test),
    pub delete: unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test),
    pub Setup:
        unsafe fn(*mut PreParserTest_ProducingAndConsumingByteData_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_ProducingAndConsumingByteData_Test_VTABLE: rt::Const<(
    rt::VTable<PreParserTest_ProducingAndConsumingByteData_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_ProducingAndConsumingByteData_Test_vtable {
        destroy: PreParserTest_ProducingAndConsumingByteData_Test::dtor,
        delete: |p0| unsafe {
            PreParserTest_ProducingAndConsumingByteData_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PreParserTest_ProducingAndConsumingByteData_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest_ProducingAndConsumingByteData_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_ProducingAndConsumingByteData_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = TestWithIsolate::i_isolate(this as *const TestWithIsolate);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator(isolate), c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        let mut buffer = vector_JsType::new();
        let _buffer = rt::guard(&raw mut buffer);
        let mut bytes = PreparseDataBuilder_ByteData::new();
        PreparseDataBuilder_ByteData::Start(&raw mut bytes, &raw mut buffer);
        PreparseDataBuilder_ByteData::Reserve(&raw mut bytes, 32);
        PreparseDataBuilder_ByteData::Reserve(&raw mut bytes, 32);
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(&raw const buffer), 32);
        rt::check!(_cmp, V8_Fatal, c"buffer.size() == 32");
        let kBufferSize: i32 = 64;
        PreparseDataBuilder_ByteData::Reserve(&raw mut bytes, kBufferSize as usize);
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(&raw const buffer), kBufferSize);
        rt::check!(_cmp, V8_Fatal, c"buffer.size() == kBufferSize");
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut bytes, 1983);
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut bytes, 2147483647);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut bytes, 4);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut bytes, 255);
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut bytes, 100);
        // Write quarter bytes between uint8s and uint32s to verify they're stored
        // correctly.
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 3);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 2);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 1);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteUint8(&raw mut bytes, 50);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 1);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 2);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 3);
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut bytes, 50);
        // End with a lonely quarter.
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 0);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 1);
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 2);
        PreparseDataBuilder_ByteData::WriteVarint32(&raw mut bytes, 0xff);
        // End with a lonely quarter.
        PreparseDataBuilder_ByteData::WriteQuarter(&raw mut bytes, 2);
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(&raw const buffer), 64);
        rt::check!(_cmp, V8_Fatal, c"buffer.size() == 64");
        let kDataSize: i32 = 21;
        let _cmp = base_CmpEQImpl_T_T_424_52daf(PreparseDataBuilder_ByteData::length(&raw const bytes), kDataSize);
        rt::check!(_cmp, V8_Fatal, c"bytes.length() == kDataSize");
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(&raw const buffer), kBufferSize);
        rt::check!(_cmp, V8_Fatal, c"buffer.size() == kBufferSize");
        // Copy buffer for sanity checks later-on.
        rt::local!(copied_buffer, vector_JsType);
        vector_JsType::__Cr_ctor_T_b7b0f(copied_buffer, &raw const buffer);
        let _copied_buffer = rt::guard(copied_buffer);
        // Move the data from the temporary buffer into the zone for later
        // serialization.
        PreparseDataBuilder_ByteData::Finalize(&raw mut bytes, zone);
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(&raw const buffer), 0);
        rt::check!(_cmp, V8_Fatal, c"buffer.size() == 0");
        let _cmp = CmpEQImpl_usize_i32(vector_JsType::size(copied_buffer), kBufferSize);
        rt::check!(_cmp, V8_Fatal, c"copied_buffer.size() == kBufferSize");
        // Serialize as a ZoneConsumedPreparseData, and read back data.
        let data_in_zone = PreparseDataBuilder_ByteData::CopyToZone(&raw mut bytes, zone, 0);
        let mut bytes_for_reading = BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_new_b68ca();
        let wrapper = ZoneVectorWrapper::new_ZoneVector_u8_ptr(ZonePreparseData::byte_data(data_in_zone));
        BaseConsumedPreparseData_ByteData_ReadingScope::<ZoneVectorWrapper>::new_ByteData_ptr(
            &raw mut bytes_for_reading,
            wrapper,
        );
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf((*ZoneVectorWrapper::op_arrow(&raw const wrapper)).data_length(), kDataSize);
        rt::check!(_cmp, V8_Fatal, c"wrapper->data_length() == kDataSize");
        for i in 0..kDataSize {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                *vector_JsType::__Cr_at_usize_ca7ed(copied_buffer, i as usize),
                (*ZoneVectorWrapper::op_arrow(&raw const wrapper)).get(i),
            );
            rt::check!(_cmp, V8_Fatal, c"copied_buffer.at(i) == wrapper->get(i)");
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadVarint32_345c0(
                &raw mut bytes_for_reading,
            ),
            1983,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 1983");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadVarint32_345c0(
                &raw mut bytes_for_reading,
            ),
            i32::MAX,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 2147483647");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadUint8_2cdb2(
                &raw mut bytes_for_reading,
            ),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadUint8_2cdb2(
                &raw mut bytes_for_reading,
            ),
            255,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 255");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadVarint32_345c0(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadUint8_2cdb2(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadUint8_2cdb2(
                &raw mut bytes_for_reading,
            ),
            100,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadUint8_2cdb2(
                &raw mut bytes_for_reading,
            ),
            50,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadVarint32_345c0(
                &raw mut bytes_for_reading,
            ),
            50,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 50");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadVarint32_345c0(
                &raw mut bytes_for_reading,
            ),
            0xff,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 0xff");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_ReadQuarter_28a35(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        rt::check!(
            !BaseConsumedPreparseData_ByteData::<ZoneVectorWrapper>::internal_HasRemainingBytes_usize_const_33acb(
                &raw const bytes_for_reading,
                1
            ),
            V8_Fatal,
            c"!bytes_for_reading.HasRemainingBytes(1)"
        );
        // Serialize as an OnHeapConsumedPreparseData, and read back data.
        let data_on_heap = DirectHandle::<PreparseData>::internal_new_T_674_f08ef(
            PreparseDataBuilder_ByteData::CopyToHeap(&raw mut bytes, isolate, 0),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            PreparseData::data_length(data_on_heap.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            kDataSize,
        );
        rt::check!(_cmp, V8_Fatal, c"data_on_heap->data_length() == kDataSize");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            PreparseData::children_length(data_on_heap.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"data_on_heap->children_length() == 0");
        let mut bytes_for_reading =
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_new_9c199();
        BaseConsumedPreparseData_ByteData_ReadingScope::<internal_Tagged_c3d49<PreparseData>>::new_ByteData_ptr(
            &raw mut bytes_for_reading,
            data_on_heap.internal_op_deref_const_6bcd5(),
        );
        for i in 0..kDataSize {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                *vector_JsType::op_index(copied_buffer, i as usize),
                PreparseData::get(data_on_heap.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
            );
            rt::check!(_cmp, V8_Fatal, c"copied_buffer[i] == data_on_heap->get(i)");
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadVarint32_1d108(
                &raw mut bytes_for_reading,
            ),
            1983,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 1983");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadVarint32_1d108(
                &raw mut bytes_for_reading,
            ),
            i32::MAX,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 2147483647");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadUint8_fb58b(
                &raw mut bytes_for_reading,
            ),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 4");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadUint8_fb58b(
                &raw mut bytes_for_reading,
            ),
            255,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 255");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadVarint32_1d108(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadUint8_fb58b(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadUint8_fb58b(
                &raw mut bytes_for_reading,
            ),
            100,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 100");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadUint8_fb58b(
                &raw mut bytes_for_reading,
            ),
            50,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadUint8() == 50");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadVarint32_1d108(
                &raw mut bytes_for_reading,
            ),
            50,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 50");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 0");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 1");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadVarint32_1d108(
                &raw mut bytes_for_reading,
            ),
            0xff,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadVarint32() == 0xff");
        let _cmp = CmpEQImpl_u8_i32(
            BaseConsumedPreparseData_ByteData::<internal_Tagged_c3d49<PreparseData>>::internal_ReadQuarter_dde90(
                &raw mut bytes_for_reading,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytes_for_reading.ReadQuarter() == 2");
        // We should have consumed all data at this point.
        rt::check!(
            !bytes_for_reading.internal_HasRemainingBytes_usize_const_e8c1c(1),
            V8_Fatal,
            c"!bytes_for_reading.HasRemainingBytes(1)"
        );
    }
}

pub static PreParserTest_ProducingAndConsumingByteData_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_ProducingAndConsumingByteData_Test_test_info_() {
    *PreParserTest_ProducingAndConsumingByteData_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ce1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProducingAndConsumingByteData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PreParserTest(),
            SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                835,
            ),
            SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                835,
            ),
            unique_ptr_3ce1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PreParserTest_ProducingAndConsumingByteData_Test>>(
                    TestFactoryImpl::<PreParserTest_ProducingAndConsumingByteData_Test>::internal_new_b79f2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTest_ProducingAndConsumingByteData_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_DefaultExpressionIsNotThis_Test {
    pub base: PreParserTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserTest_DefaultExpressionIsNotThis_Test_vtable {
    pub destroy: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test),
    pub delete: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test),
    pub SetUp: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test),
    pub TearDown: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test),
    pub TestBody: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test),
    pub Setup: unsafe fn(*mut PreParserTest_DefaultExpressionIsNotThis_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PreParserTest_DefaultExpressionIsNotThis_Test_VTABLE: rt::Const<(
    rt::VTable<PreParserTest_DefaultExpressionIsNotThis_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PreParserTest_DefaultExpressionIsNotThis_Test_vtable {
        destroy: PreParserTest_DefaultExpressionIsNotThis_Test::dtor,
        delete: |p0| unsafe {
            PreParserTest_DefaultExpressionIsNotThis_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PreParserTest_DefaultExpressionIsNotThis_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PreParserTest_DefaultExpressionIsNotThis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PreParserTest::ctor(this as *mut PreParserTest);
        *(this as *mut *const rt::Table) =
            &raw const PreParserTest_DefaultExpressionIsNotThis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::check!(!PreParserExpression::Default_().IsThis(), V8_Fatal, c"!PreParserExpression::Default().IsThis()");
        rt::check!(PreParserExpression::This().IsThis(), V8_Fatal, c"PreParserExpression::This().IsThis()");
        rt::check!(
            !PreParserExpression::Property().IsThisProperty(),
            V8_Fatal,
            c"!PreParserExpression::Property().IsThisProperty()"
        );
        rt::check!(
            PreParserExpression::ThisProperty().IsThisProperty(),
            V8_Fatal,
            c"PreParserExpression::ThisProperty().IsThisProperty()"
        );
        rt::check!(
            !PreParserExpression::PrivateReference().IsThisProperty(),
            V8_Fatal,
            c"!PreParserExpression::PrivateReference().IsThisProperty()"
        );
        rt::check!(
            PreParserExpression::ThisPrivateReference().IsThisProperty(),
            V8_Fatal,
            c"PreParserExpression::ThisPrivateReference().IsThisProperty()"
        );
    }
}

pub static PreParserTest_DefaultExpressionIsNotThis_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PreParserTest_DefaultExpressionIsNotThis_Test_test_info_() {
    *PreParserTest_DefaultExpressionIsNotThis_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1cb9_bd3a43a87a8f1cb9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PreParserTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DefaultExpressionIsNotThis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PreParserTest(),
            SuiteApiResolver::<PreParserTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                1010,
            ),
            SuiteApiResolver::<PreParserTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/parser/preparser-unittest.cc".as_ptr(),
                1010,
            ),
            __Cr_unique_ptr_1cb9_bd3a43a87a8f1cb9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PreParserTest_DefaultExpressionIsNotThis_Test>>(
                    TestFactoryImpl::<PreParserTest_DefaultExpressionIsNotThis_Test>::internal_new_04f43(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PreParserTest_DefaultExpressionIsNotThis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PreParserTest::dtor(this as *mut PreParserTest); }
}
