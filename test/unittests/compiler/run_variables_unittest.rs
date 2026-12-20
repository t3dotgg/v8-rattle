// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-variables-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Value, MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::api::api::Utils;
use crate::src::base::strings::SNPrintF;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::utils::utils::PrintF;
use crate::test_::shared::copies::lib::array::array_i8_512;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_0a6e, make_unique_1a64, make_unique_3cc5, make_unique_8090, make_unique_c9c1, unique_ptr_5bd1,
    unique_ptr_aaf2, unique_ptr_b98b, unique_ptr_b9a4, unique_ptr_bdae,
};
use crate::test_::unittests::copies::lib::array::{array_TestCase_11, array_TestCase_6};
use crate::test_::unittests::copies::lib::span::span_const_TestCase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> Local_Value {
    let context = Isolate::GetCurrentContext(isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub code: string_view,
    pub expected_truthy: string_view,
    pub expected_falsy: string_view,
}

pub static kThrows: rt::Const<string_view> = rt::Const::new(string_view { __data_: c"throws".as_ptr(), __size_: 6 });

pub static kLoadTests: rt::Const<array_TestCase_11> = rt::Const::new(array_TestCase_11 {
    __elems_: [
        TestCase {
            code: string_view { __data_: c"var x = a; r = x".as_ptr(), __size_: 16 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"var x = (r = x)".as_ptr(), __size_: 15 },
            expected_truthy: string_view { __data_: c"undefined".as_ptr(), __size_: 9 },
            expected_falsy: string_view { __data_: c"undefined".as_ptr(), __size_: 9 },
        },
        TestCase {
            code: string_view { __data_: c"var x = (a?1:2); r = x".as_ptr(), __size_: 22 },
            expected_truthy: string_view { __data_: c"1".as_ptr(), __size_: 1 },
            expected_falsy: string_view { __data_: c"2".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"const x = a; r = x".as_ptr(), __size_: 18 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"const x = (a?3:4); r = x".as_ptr(), __size_: 24 },
            expected_truthy: string_view { __data_: c"3".as_ptr(), __size_: 1 },
            expected_falsy: string_view { __data_: c"4".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; const x = a; r = x".as_ptr(), __size_: 32 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; const x = (r = x)".as_ptr(), __size_: 31 },
            expected_truthy: string_view { __data_: c"throws".as_ptr(), __size_: 6 },
            expected_falsy: string_view { __data_: c"throws".as_ptr(), __size_: 6 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; const x = (a?5:6); r = x".as_ptr(), __size_: 38 },
            expected_truthy: string_view { __data_: c"5".as_ptr(), __size_: 1 },
            expected_falsy: string_view { __data_: c"6".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = a; r = x".as_ptr(), __size_: 30 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = (r = x)".as_ptr(), __size_: 29 },
            expected_truthy: string_view { __data_: c"throws".as_ptr(), __size_: 6 },
            expected_falsy: string_view { __data_: c"throws".as_ptr(), __size_: 6 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = (a?7:8); r = x".as_ptr(), __size_: 36 },
            expected_truthy: string_view { __data_: c"7".as_ptr(), __size_: 1 },
            expected_falsy: string_view { __data_: c"8".as_ptr(), __size_: 1 },
        },
    ],
});

pub static kStoreTests: rt::Const<array_TestCase_6> = rt::Const::new(array_TestCase_6 {
    __elems_: [
        TestCase {
            code: string_view { __data_: c"var x = 1; x = a; r = x".as_ptr(), __size_: 23 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"var x = (a?(x=4,2):3); r = x".as_ptr(), __size_: 28 },
            expected_truthy: string_view { __data_: c"2".as_ptr(), __size_: 1 },
            expected_falsy: string_view { __data_: c"3".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"var x = (a?4:5); x = a; r = x".as_ptr(), __size_: 29 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = 1; x = a; r = x".as_ptr(), __size_: 37 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = (a?(x=4,2):3); r = x".as_ptr(), __size_: 42 },
            expected_truthy: string_view { __data_: c"throws".as_ptr(), __size_: 6 },
            expected_falsy: string_view { __data_: c"3".as_ptr(), __size_: 1 },
        },
        TestCase {
            code: string_view { __data_: c"'use strict'; let x = (a?4:5); x = a; r = x".as_ptr(), __size_: 43 },
            expected_truthy: string_view { __data_: c"123".as_ptr(), __size_: 3 },
            expected_falsy: string_view { __data_: c"0".as_ptr(), __size_: 1 },
        },
    ],
});

pub unsafe fn RunVariableTests(
    isolate: *mut crate::src::execution::isolate::Isolate,
    source_format: string_view,
    test_cases: span_const_TestCase,
) {
    for i in 0..test_cases.size() {
        let test_case: *const TestCase = test_cases.op_index(i);
        rt::large!(buffer, array_i8_512);
        SNPrintF(
            span_i8::new_i8_512(buffer),
            source_format.__Cr_data_const_6cc5d(),
            rt::va!((*test_case).code.__Cr_data_const_6cc5d()),
        );
        PrintF(c"#%zu: %s\n".as_ptr(), rt::va!(i, array_i8_512::data(buffer)));
        let mut tester = rt::room!(FunctionTester);
        FunctionTester::ctor(&raw mut tester, isolate, array_i8_512::data(buffer), 0);
        // Check function with non-falsey parameter.
        if !op_eq_i8_char_traits_i8_1((*test_case).expected_truthy, *kThrows.p()) {
            let expected_result = Utils::OpenDirectHandle_Data_ptr(
                Local_Value::op_deref(&CompileRun(
                    isolate as *mut Isolate,
                    (*test_case).expected_truthy.__Cr_data_const_6cc5d(),
                )) as *const Data,
                false,
            );
            FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
                &raw mut tester,
                expected_result,
                DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut tester, 123.0)),
                DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::CheckThrows_DirectHandle_Object(
                &raw mut tester,
                DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut tester, 123.0)),
                DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut tester, c"result".as_ptr())),
            );
        }
        // Check function with falsey parameter.
        if !op_eq_i8_char_traits_i8_1((*test_case).expected_falsy, *kThrows.p()) {
            let expected_result = Utils::OpenDirectHandle_Data_ptr(
                Local_Value::op_deref(&CompileRun(
                    isolate as *mut Isolate,
                    (*test_case).expected_falsy.__Cr_data_const_6cc5d(),
                )) as *const Data,
                false,
            );
            FunctionTester::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
                &raw mut tester,
                expected_result,
                DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut tester, 0.0)),
                DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::CheckThrows_DirectHandle_Object(
                &raw mut tester,
                DirectHandle_Object::new_Object(FunctionTester::NewNumber(&raw mut tester, 0.0)),
                DirectHandle_Object::new_String_(FunctionTester::NewString(&raw mut tester, c"result".as_ptr())),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_StackLoadVariables_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_StackLoadVariables_Test_vtable {
    pub destroy: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test),
    pub delete: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test),
    pub SetUp: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test),
    pub TearDown: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test),
    pub TestBody: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test),
    pub Setup: unsafe fn(*mut RunVariablesTest_StackLoadVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunVariablesTest_StackLoadVariables_Test_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTest_StackLoadVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTest_StackLoadVariables_Test_vtable {
        destroy: RunVariablesTest_StackLoadVariables_Test::dtor,
        delete: |p0| unsafe {
            RunVariablesTest_StackLoadVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunVariablesTest_StackLoadVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunVariablesTest_StackLoadVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunVariablesTest_StackLoadVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunVariableTests(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            *RunVariablesTest_StackLoadVariables_Test_TestBody_source.p(),
            span_const_TestCase::new_TestCase_11(kLoadTests.p()),
        );
    }
}

pub static RunVariablesTest_StackLoadVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunVariablesTest_StackLoadVariables_Test_test_info_() {
    *RunVariablesTest_StackLoadVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bdae);
        string::ctor_0(t_1.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackLoadVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                97,
            ),
            unique_ptr_bdae::release({
                *t_4.p() = make_unique_1a64();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTest_StackLoadVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static RunVariablesTest_StackLoadVariables_Test_TestBody_source: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"(function(a,r) { %s; return r; })".as_ptr(), __size_: 33 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_ContextLoadVariables_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_ContextLoadVariables_Test_vtable {
    pub destroy: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test),
    pub delete: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test),
    pub SetUp: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test),
    pub TearDown: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test),
    pub TestBody: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test),
    pub Setup: unsafe fn(*mut RunVariablesTest_ContextLoadVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunVariablesTest_ContextLoadVariables_Test_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTest_ContextLoadVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTest_ContextLoadVariables_Test_vtable {
        destroy: RunVariablesTest_ContextLoadVariables_Test::dtor,
        delete: |p0| unsafe {
            RunVariablesTest_ContextLoadVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunVariablesTest_ContextLoadVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunVariablesTest_ContextLoadVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunVariablesTest_ContextLoadVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunVariableTests(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            *RunVariablesTest_ContextLoadVariables_Test_TestBody_source.p(),
            span_const_TestCase::new_TestCase_11(kLoadTests.p()),
        );
    }
}

pub static RunVariablesTest_ContextLoadVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunVariablesTest_ContextLoadVariables_Test_test_info_() {
    *RunVariablesTest_ContextLoadVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aaf2);
        string::ctor_0(t_1.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextLoadVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_aaf2::release({
                *t_4.p() = make_unique_8090();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTest_ContextLoadVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static RunVariablesTest_ContextLoadVariables_Test_TestBody_source: rt::Const<string_view> =
    rt::Const::new(string_view {
        __data_: c"(function(a,r) { %s; function f() {x} return r; })".as_ptr(),
        __size_: 50,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_StackStoreVariables_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_StackStoreVariables_Test_vtable {
    pub destroy: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test),
    pub delete: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test),
    pub SetUp: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test),
    pub TearDown: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test),
    pub TestBody: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test),
    pub Setup: unsafe fn(*mut RunVariablesTest_StackStoreVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunVariablesTest_StackStoreVariables_Test_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTest_StackStoreVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTest_StackStoreVariables_Test_vtable {
        destroy: RunVariablesTest_StackStoreVariables_Test::dtor,
        delete: |p0| unsafe {
            RunVariablesTest_StackStoreVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunVariablesTest_StackStoreVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunVariablesTest_StackStoreVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunVariablesTest_StackStoreVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunVariableTests(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            *RunVariablesTest_StackStoreVariables_Test_TestBody_source.p(),
            span_const_TestCase::new_TestCase_6(kStoreTests.p()),
        );
    }
}

pub static RunVariablesTest_StackStoreVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunVariablesTest_StackStoreVariables_Test_test_info_() {
    *RunVariablesTest_StackStoreVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5bd1);
        string::ctor_0(t_1.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackStoreVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_5bd1::release({
                *t_4.p() = make_unique_c9c1();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTest_StackStoreVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static RunVariablesTest_StackStoreVariables_Test_TestBody_source: rt::Const<string_view> =
    rt::Const::new(string_view { __data_: c"(function(a,r) { %s; return r; })".as_ptr(), __size_: 33 });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_ContextStoreVariables_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_ContextStoreVariables_Test_vtable {
    pub destroy: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test),
    pub delete: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test),
    pub SetUp: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test),
    pub TearDown: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test),
    pub TestBody: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test),
    pub Setup: unsafe fn(*mut RunVariablesTest_ContextStoreVariables_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunVariablesTest_ContextStoreVariables_Test_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTest_ContextStoreVariables_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTest_ContextStoreVariables_Test_vtable {
        destroy: RunVariablesTest_ContextStoreVariables_Test::dtor,
        delete: |p0| unsafe {
            RunVariablesTest_ContextStoreVariables_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunVariablesTest_ContextStoreVariables_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunVariablesTest_ContextStoreVariables_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunVariablesTest_ContextStoreVariables_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunVariableTests(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            *RunVariablesTest_ContextStoreVariables_Test_TestBody_source.p(),
            span_const_TestCase::new_TestCase_6(kStoreTests.p()),
        );
    }
}

pub static RunVariablesTest_ContextStoreVariables_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunVariablesTest_ContextStoreVariables_Test_test_info_() {
    *RunVariablesTest_ContextStoreVariables_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b98b);
        string::ctor_0(t_1.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ContextStoreVariables".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                113,
            ),
            unique_ptr_b98b::release({
                *t_4.p() = make_unique_3cc5();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTest_ContextStoreVariables_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static RunVariablesTest_ContextStoreVariables_Test_TestBody_source: rt::Const<string_view> =
    rt::Const::new(string_view {
        __data_: c"(function(a,r) { %s; function f() {x} return r; })".as_ptr(),
        __size_: 50,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_SelfReferenceVariable_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTest_SelfReferenceVariable_Test_vtable {
    pub destroy: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test),
    pub delete: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test),
    pub SetUp: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test),
    pub TearDown: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test),
    pub TestBody: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test),
    pub Setup: unsafe fn(*mut RunVariablesTest_SelfReferenceVariable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static RunVariablesTest_SelfReferenceVariable_Test_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTest_SelfReferenceVariable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunVariablesTest_SelfReferenceVariable_Test_vtable {
        destroy: RunVariablesTest_SelfReferenceVariable_Test::dtor,
        delete: |p0| unsafe {
            RunVariablesTest_SelfReferenceVariable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RunVariablesTest_SelfReferenceVariable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl RunVariablesTest_SelfReferenceVariable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const RunVariablesTest_SelfReferenceVariable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut T = rt::room!(FunctionTester);
        FunctionTester::ctor(
            &raw mut T,
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            c"(function self() { return self; })".as_ptr(),
            0,
        );
        FunctionTester::CheckCall(&raw mut T, DirectHandle_Object::new_JSFunction(T.function));
        CompileRun(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            c"var self = 'not a function'".as_ptr(),
        );
        FunctionTester::CheckCall(&raw mut T, DirectHandle_Object::new_JSFunction(T.function));
    }
}

pub static RunVariablesTest_SelfReferenceVariable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RunVariablesTest_SelfReferenceVariable_Test_test_info_() {
    *RunVariablesTest_SelfReferenceVariable_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9a4);
        string::ctor_0(t_1.p(), c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelfReferenceVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_b9a4::release({
                *t_4.p() = make_unique_0a6e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunVariablesTest_SelfReferenceVariable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}
