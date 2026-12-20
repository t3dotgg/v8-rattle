// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/parser/parse-decision-unittest.cc

use crate::include::v8_local_handle::{MaybeLocal_String_, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::HandleScope;
use crate::src::objects::casting::{Cast_Script_HeapObject_Tagged, Cast_String__String__Tagged};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfo_ScriptIterator};
use crate::src::torque::copies::lib::unordered_map::unordered_map_string_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_2298, make_unique_554e, make_unique_e318, unique_ptr_591b, unique_ptr_a7ad, unique_ptr_b36f,
};
use crate::test_::unittests::copies::lib::__utility::pair::make_pair_i8_ptr_bool;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ParseDecisionTest, SuiteApiResolver_ParseDecisionTest,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_vtable {
    pub destroy: unsafe fn(*mut ParseDecisionTest),
    pub delete: unsafe fn(*mut ParseDecisionTest),
    pub SetUp: unsafe fn(*mut ParseDecisionTest),
    pub TearDown: unsafe fn(*mut ParseDecisionTest),
    pub TestBody: unsafe fn(*mut ParseDecisionTest),
    pub Setup: unsafe fn(*mut ParseDecisionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseDecisionTest_VTABLE: rt::Const<(rt::VTable<ParseDecisionTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ParseDecisionTest_vtable {
            destroy: ParseDecisionTest::dtor,
            delete: |p0| unsafe {
                ParseDecisionTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ParseDecisionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const ParseDecisionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    #[inline]
    pub unsafe fn Compile(this: *mut Self, source: *const i8) -> v8_Local_Script_c65f6 {
        v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            TestWithContext::context(this as *const TestWithContext),
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                source,
                new_string_type::kNormal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
    }
}

// Record the 'compiled' state of all top level functions.
pub unsafe fn GetTopLevelFunctionInfo(
    isolate: *mut Isolate,
    script: v8_Local_Script_c65f6,
    is_compiled: *mut unordered_map_string_bool,
) {
    // Get the v8::internal::Script object from the API v8::Script.
    // The API object 'wraps' the compiled top-level function, not the i::Script.
    let toplevel_fn =
        Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(v8_Local_Script_c65f6::op_deref(&raw const script), false);
    let mut iterator = rt::room!(SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(
        &raw mut iterator,
        isolate,
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(JSFunction::shared(toplevel_fn.op_arrow().op_arrow().op_arrow()).op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
    );
    let mut shared = SharedFunctionInfo_ScriptIterator::Next(&raw mut iterator);
    while !shared.base.is_null() {
        {
            let mut name = crate::src::objects::string::String_::ToCString(
                Cast_String__String__Tagged(
                    SharedFunctionInfo::Name(shared.op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<usize>(),
            );
            let _name = rt::guard(&raw mut name);
            unordered_map_string_bool::insert_pair_i8_ptr_bool_0(
                is_compiled,
                &mut make_pair_i8_ptr_bool(name.get(), SharedFunctionInfo::is_compiled(shared.op_arrow())),
            );
        }
        shared = SharedFunctionInfo_ScriptIterator::Next(&raw mut iterator);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_GetTopLevelFunctionInfo_Test {
    pub base: ParseDecisionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_GetTopLevelFunctionInfo_Test_vtable {
    pub destroy: unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test),
    pub delete: unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test),
    pub SetUp: unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test),
    pub TearDown: unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test),
    pub TestBody: unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test),
    pub Setup:
        unsafe fn(*mut ParseDecisionTest_GetTopLevelFunctionInfo_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseDecisionTest_GetTopLevelFunctionInfo_Test_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTest_GetTopLevelFunctionInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTest_GetTopLevelFunctionInfo_Test_vtable {
        destroy: ParseDecisionTest_GetTopLevelFunctionInfo_Test::dtor,
        delete: |p0| unsafe {
            ParseDecisionTest_GetTopLevelFunctionInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseDecisionTest_GetTopLevelFunctionInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseDecisionTest_GetTopLevelFunctionInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParseDecisionTest::ctor(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const ParseDecisionTest_GetTopLevelFunctionInfo_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        let mut is_compiled = unordered_map_string_bool::__Cr_new_ce6d5();
        let _is_compiled = rt::guard(&raw mut is_compiled);
        GetTopLevelFunctionInfo(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            ParseDecisionTest::Compile(
                this as *mut ParseDecisionTest,
                ParseDecisionTest_GetTopLevelFunctionInfo_Test_TestBody_src.p() as *const i8,
            ),
            &raw mut is_compiled,
        );
    }
}

pub static ParseDecisionTest_GetTopLevelFunctionInfo_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseDecisionTest_GetTopLevelFunctionInfo_Test_test_info_() {
    *ParseDecisionTest_GetTopLevelFunctionInfo_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b36f);
        string::ctor_0(t_1.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetTopLevelFunctionInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_ParseDecisionTest(),
            SuiteApiResolver_ParseDecisionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver_ParseDecisionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_b36f::release({
                *t_4.p() = make_unique_554e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseDecisionTest_GetTopLevelFunctionInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParseDecisionTest::dtor(this as *mut ParseDecisionTest); }
}

pub static ParseDecisionTest_GetTopLevelFunctionInfo_Test_TestBody_src: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"function foo() { var a; }\n"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test {
    pub base: ParseDecisionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test),
    pub delete: unsafe fn(*mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test),
    pub SetUp: unsafe fn(*mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test),
    pub TearDown: unsafe fn(*mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test),
    pub TestBody: unsafe fn(*mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test),
    pub Setup: unsafe fn(
        *mut ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_vtable {
        destroy: ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test::dtor,
        delete: |p0| unsafe {
            ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParseDecisionTest::ctor(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        // Test parenthesized, exclaimed, and regular functions. Make sure these
        // occur both intermixed and after each other, to make sure the 'reset'
        // mechanism works.
        let mut is_compiled = unordered_map_string_bool::__Cr_new_ce6d5();
        let _is_compiled = rt::guard(&raw mut is_compiled);
        GetTopLevelFunctionInfo(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            ParseDecisionTest::Compile(
                this as *mut ParseDecisionTest,
                ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_TestBody_src.p() as *const i8,
            ),
            &raw mut is_compiled,
        );
    }
}

pub static ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_test_info_() {
    *ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_591b);
        string::ctor_0(t_1.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EagerlyCompileImmediateUseFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTypeId_ParseDecisionTest(),
            SuiteApiResolver_ParseDecisionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver_ParseDecisionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_591b::release({
                *t_4.p() = make_unique_2298();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParseDecisionTest::dtor(this as *mut ParseDecisionTest); }
}

// Test parenthesized, exclaimed, and regular functions. Make sure these
// occur both intermixed and after each other, to make sure the 'reset'
// mechanism works.
pub static ParseDecisionTest_EagerlyCompileImmediateUseFunctions_Test_TestBody_src: rt::Const<[i8; 274]> = rt::Const::new(rt::chars(b"function normal() { var a; }\n(function parenthesized() { var b; })()\n!function exclaimed() { var c; }() \nfunction normal2() { var d; }\n(function parenthesized2() { var e; })()\nfunction normal3() { var f; }\n!function exclaimed2() { var g; }() \nfunction normal4() { var h; }\n"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_CommaFunctionSequence_Test {
    pub base: ParseDecisionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseDecisionTest_CommaFunctionSequence_Test_vtable {
    pub destroy: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test),
    pub delete: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test),
    pub SetUp: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test),
    pub TearDown: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test),
    pub TestBody: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test),
    pub Setup: unsafe fn(*mut ParseDecisionTest_CommaFunctionSequence_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ParseDecisionTest_CommaFunctionSequence_Test_VTABLE: rt::Const<(
    rt::VTable<ParseDecisionTest_CommaFunctionSequence_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ParseDecisionTest_CommaFunctionSequence_Test_vtable {
        destroy: ParseDecisionTest_CommaFunctionSequence_Test::dtor,
        delete: |p0| unsafe {
            ParseDecisionTest_CommaFunctionSequence_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ParseDecisionTest_CommaFunctionSequence_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ParseDecisionTest_CommaFunctionSequence_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ParseDecisionTest::ctor(this as *mut ParseDecisionTest);
        *(this as *mut *const rt::Table) =
            &raw const ParseDecisionTest_CommaFunctionSequence_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).lazy.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)));
        let mut is_compiled = unordered_map_string_bool::__Cr_new_ce6d5();
        let _is_compiled = rt::guard(&raw mut is_compiled);
        GetTopLevelFunctionInfo(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            ParseDecisionTest::Compile(
                this as *mut ParseDecisionTest,
                ParseDecisionTest_CommaFunctionSequence_Test_TestBody_src.p() as *const i8,
            ),
            &raw mut is_compiled,
        );
    }
}

pub static ParseDecisionTest_CommaFunctionSequence_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ParseDecisionTest_CommaFunctionSequence_Test_test_info_() {
    *ParseDecisionTest_CommaFunctionSequence_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7ad);
        string::ctor_0(t_1.p(), c"ParseDecisionTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CommaFunctionSequence".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    102,
                );
                t_2.live()
            },
            GetTypeId_ParseDecisionTest(),
            SuiteApiResolver_ParseDecisionTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                102,
            ),
            SuiteApiResolver_ParseDecisionTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/parser/parse-decision-unittest.cc".as_ptr(),
                102,
            ),
            unique_ptr_a7ad::release({
                *t_4.p() = make_unique_e318();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ParseDecisionTest_CommaFunctionSequence_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ParseDecisionTest::dtor(this as *mut ParseDecisionTest); }
}

pub static ParseDecisionTest_CommaFunctionSequence_Test_TestBody_src: rt::Const<[i8; 53]> =
    rt::Const::new(rt::chars(b"!function a(){}(),function b(){}(),function c(){}();"));
