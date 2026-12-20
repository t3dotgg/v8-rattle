// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/deoptimizer/deoptimization-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Function, Local_Object, Local_Value, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_i32;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::strings::SNPrintF;
use crate::src::flags::flags::{FlagValue_bool, FlagValue_i32, v8_flags};
use crate::src::handles::handles::DirectHandle_JSFunction;
use crate::src::objects::casting::Cast_JSFunction_JSReceiver_Handle;
use crate::src::objects::js_function::JSFunction;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_44f6_712_044f6, __Cr_make_unique_4f7e_712_34f7e, __Cr_make_unique_8378_712_b8378,
    __Cr_make_unique_d088_712_8d088, __Cr_unique_ptr_11d0_211d0, __Cr_unique_ptr_aacf_7aacf,
    __Cr_unique_ptr_ccd3_accd3, make_unique_18dd, make_unique_26df, make_unique_2999, make_unique_3176,
    make_unique_582e, make_unique_78d3, make_unique_9816, make_unique_a109, make_unique_b396, make_unique_bd3b,
    make_unique_f897, make_unique_f9e6, unique_ptr_17a1, unique_ptr_21bb, unique_ptr_23c1, unique_ptr_31f6,
    unique_ptr_3d10, unique_ptr_6856, unique_ptr_8550, unique_ptr_85be, unique_ptr_90ed, unique_ptr_bc6a,
    unique_ptr_c4f1, unique_ptr_df7b, unique_ptr_f13a,
};
use crate::test_::unittests::copies::lib::array::array_i8_80;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_69fe, GetTypeId_DeoptimizationTest, SuiteApiResolver_908f, SuiteApiResolver_DeoptimizationTest,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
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
pub struct DeoptimizationTest {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest),
    pub delete: unsafe fn(*mut DeoptimizationTest),
    pub SetUp: unsafe fn(*mut DeoptimizationTest),
    pub TearDown: unsafe fn(*mut DeoptimizationTest),
    pub TestBody: unsafe fn(*mut DeoptimizationTest),
    pub Setup: unsafe fn(*mut DeoptimizationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_VTABLE: rt::Const<(rt::VTable<DeoptimizationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeoptimizationTest_vtable {
            destroy: DeoptimizationTest::dtor,
            delete: |p0| unsafe {
                DeoptimizationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeoptimizationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const DeoptimizationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }

    #[inline]
    pub unsafe fn GetJSFunction(this: *mut Self, property_name: *const i8) -> DirectHandle_JSFunction {
        let fun =
            Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext,
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, property_name)),
            )));
        DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_JSReceiver_Handle(
            Utils::OpenHandle_Function_ptr(Local_Function::op_deref(&raw const fun), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

// Utility class to set the following runtime flags when constructed and return
// to their default state when destroyed:
//   --minimum-invocations-before-optimization --allow-natives-syntax
//   --noturbo-inlining
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowNativesSyntaxNoInlining {
    pub minimum_invocations_: i32,
    pub allow_natives_syntax_: bool,
    pub turbo_inlining_: bool,
}

impl rt::Destroy for AllowNativesSyntaxNoInlining {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowNativesSyntaxNoInlining) { AllowNativesSyntaxNoInlining::dtor(this) }
}

impl AllowNativesSyntaxNoInlining {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            minimum_invocations_: (*v8_flags.p()).minimum_invocations_before_optimization.to_i32(),
            allow_natives_syntax_: (*v8_flags.p()).allow_natives_syntax.to_bool(),
            turbo_inlining_: (*v8_flags.p()).turbo_inlining.to_bool(),
        };
        FlagValue_i32::Set(&raw mut (*v8_flags.p()).minimum_invocations_before_optimization, 0);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, false);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue_i32::Set(
            &raw mut (*v8_flags.p()).minimum_invocations_before_optimization,
            (*this).minimum_invocations_,
        );
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, (*this).allow_natives_syntax_);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).turbo_inlining, (*this).turbo_inlining_);
    }
}

pub unsafe fn CheckJsInt32(expected: i32, variable_name: *const i8, context: Local_Context) {
    let str_ = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        variable_name,
        new_string_type::kNormal,
        -1,
    ));
    let _cmp = CmpEQImpl_i32_i32(
        expected,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context))),
                context,
                Local_Value::new_String_(str_),
            ))),
            context,
        )),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"expected == context->Global() ->Get(context, str) .ToLocalChecked() ->Int32Value(context) .FromJust()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimple_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimple_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test),
    pub Setup: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeSimple_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeSimple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeSimple_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeSimple_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeSimple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeSimple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeSimple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeSimple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Test lazy deoptimization of a simple function.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;function h() { if (count == 2) %DeoptimizeFunction(f); }function g() { count++; h(); }function f() { g(); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f();%OptimizeFunctionOnNextCall(f);f();".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function. Call the function after the
        // deoptimization while it is still activated further down the stack.
        {
            let _options_2 = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false); }function f(x) { if (x) { g(); } else { return } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true);%OptimizeFunctionOnNextCall(f);f(true);".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static DeoptimizationTest_DeoptimizeSimple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeSimple_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeSimple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_aacf_7aacf);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                109,
            ),
            __Cr_unique_ptr_aacf_7aacf::release({
                *t_4.p() = __Cr_make_unique_8378_712_b8378();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeSimple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimpleWithArguments_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationTest_DeoptimizeSimpleWithArguments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeSimpleWithArguments_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeSimpleWithArguments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeSimpleWithArguments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeSimpleWithArguments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Test lazy deoptimization of a simple function with some arguments.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;function h(x) { if (count == 2) %DeoptimizeFunction(f); }function g(x, y) { count++; h(x); }function f(x, y, z) { g(1,x); y+z; };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, \"2\", false);%OptimizeFunctionOnNextCall(f);f(1, \"2\", false);".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function with some arguments. Call the
        // function after the deoptimization while it is still activated further down
        // the stack.
        {
            let _options_2 = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;function g(x, y) { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false, 1, y); }function f(x, y, z) { if (x) { g(x, y); } else { return y + z; } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true, 1, \"2\");%OptimizeFunctionOnNextCall(f);f(true, 1, \"2\");".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeSimpleWithArguments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_21bb);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeSimpleWithArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_21bb::release({
                *t_4.p() = make_unique_bd3b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeSimpleWithArguments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimpleNested_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeSimpleNested_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test),
    pub Setup:
        unsafe fn(*mut DeoptimizationTest_DeoptimizeSimpleNested_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeSimpleNested_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeSimpleNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeSimpleNested_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeSimpleNested_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeSimpleNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeSimpleNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeSimpleNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeSimpleNested_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Test lazy deoptimization of a simple function. Have a nested function call
        // do the deoptimization.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;function h(x, y, z) { return x + y + z; }function g(z) { count++;                if (count == 2) %DeoptimizeFunction(f);                return z;}function f(x,y,z) { return h(x, y, g(z)); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, 2, 3);%OptimizeFunctionOnNextCall(f);result = f(1, 2, 3);".as_ptr());
            v8_TestWithIsolate::InvokeMajorGC(
                this as *mut v8_TestWithIsolate,
                std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
            );
            CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
            CheckJsInt32(6, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
            rt::check!(
                !JSFunction::HasAttachedOptimizedCode(
                    DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
                ),
                V8_Fatal,
                c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
            );
        }
    }
}

pub static DeoptimizationTest_DeoptimizeSimpleNested_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeSimpleNested_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeSimpleNested_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc6a);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeSimpleNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                202,
            ),
            unique_ptr_bc6a::release({
                *t_4.p() = make_unique_b396();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeSimpleNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeRecursive_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeRecursive_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test),
    pub Setup: unsafe fn(*mut DeoptimizationTest_DeoptimizeRecursive_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeRecursive_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeRecursive_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeRecursive_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeRecursive_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeRecursive_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeRecursive_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeRecursive_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeRecursive_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            // Test lazy deoptimization of a simple function called recursively. Call
            // the function recursively a number of times before deoptimizing it.
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var calls = 0;function g() { count++; if (count == 2) %DeoptimizeFunction(f); }function f(x) { calls++; if (x > 0) { f(x - 1); } else { g(); } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(10);%OptimizeFunctionOnNextCall(f);f(10);".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(22, c"calls".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        let fun =
            Local_Function::Cast_Value(MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                    this as *const TestWithContext,
                )))),
                TestWithContext::context(this as *const TestWithContext),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, c"f".as_ptr())),
            )));
        rt::check!(!fun.base.base.IsEmpty(), V8_Fatal, c"!fun.IsEmpty()");
    }
}

pub static DeoptimizationTest_DeoptimizeRecursive_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeRecursive_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeRecursive_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_23c1);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeRecursive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    232,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                232,
            ),
            unique_ptr_23c1::release({
                *t_4.p() = make_unique_582e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeRecursive_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeMultiple_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeMultiple_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test),
    pub Setup: unsafe fn(*mut DeoptimizationTest_DeoptimizeMultiple_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeMultiple_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeMultiple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeMultiple_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeMultiple_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeMultiple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeMultiple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeMultiple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeMultiple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { g(); };function f3(x, y, z) { f4(); return x + y + z; };function f2(x, y) { return x + f3(y + 1, y + 1, y + 1) + y; };function f1(x) { return f2(x + 1, x + 1) + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);f1(1);%OptimizeFunctionOnNextCall(f1);result = f1(1);".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(14, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationTest_DeoptimizeMultiple_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeMultiple_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeMultiple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6856);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeMultiple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                261,
            ),
            unique_ptr_6856::release({
                *t_4.p() = make_unique_f9e6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeMultiple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeConstructor_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeConstructor_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test),
    pub Setup: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeConstructor_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeConstructor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeConstructor_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeConstructor_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeConstructor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeConstructor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeConstructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeConstructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f() {  g(); };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f() instanceof f;%OptimizeFunctionOnNextCall(f);result = new f() instanceof f;".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            Value::IsTrue(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"result".as_ptr()
                    ))
                )
            ))),
            V8_Fatal,
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
        {
            let _options_2 = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f(x, y) { this.x = x; g(); this.y = y; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f(1, 2);%OptimizeFunctionOnNextCall(f);result = new f(1, 2);result = result.x + result.y;".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(3, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationTest_DeoptimizeConstructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeConstructor_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeConstructor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c4f1);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                296,
            ),
            unique_ptr_c4f1::release({
                *t_4.p() = make_unique_78d3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeConstructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeConstructorMultiple_Test {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest_DeoptimizeConstructorMultiple_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test),
    pub delete: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationTest_DeoptimizeConstructorMultiple_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationTest_DeoptimizeConstructorMultiple_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTest_DeoptimizeConstructorMultiple_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationTest_DeoptimizeConstructorMultiple_Test_vtable {
        destroy: DeoptimizationTest_DeoptimizeConstructorMultiple_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationTest_DeoptimizeConstructorMultiple_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationTest_DeoptimizeConstructorMultiple_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationTest_DeoptimizeConstructorMultiple_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationTest_DeoptimizeConstructorMultiple_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { this.result = x; g(); };function f3(x, y, z) { this.result = new f4(x + y + z).result; };function f2(x, y) {    this.result = x + new f3(y + 1, y + 1, y + 1).result + y; };function f1(x) { this.result = new f2(x + 1, x + 1).result + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);new f1(1).result;%OptimizeFunctionOnNextCall(f1);result = new f1(1).result;".as_ptr());
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        CheckJsInt32(2, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(14, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationTest_DeoptimizeConstructorMultiple_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeoptimizationTest_DeoptimizeConstructorMultiple_Test_test_info_() {
    *DeoptimizationTest_DeoptimizeConstructorMultiple_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8550);
        string::ctor_0(t_1.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeConstructorMultiple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            GetTypeId_DeoptimizationTest(),
            SuiteApiResolver_DeoptimizationTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver_DeoptimizationTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                343,
            ),
            unique_ptr_8550::release({
                *t_4.p() = make_unique_f897();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTest_DeoptimizeConstructorMultiple_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest {
    pub base: DeoptimizationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub Setup:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationTest::ctor(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeoptimizationTest::dtor(this as *mut DeoptimizationTest); }

    #[inline]
    pub unsafe fn CompileConstructorWithDeoptimizingValueOf(this: *mut Self) {
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.valueOf = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 8};".as_ptr());
    }

    #[inline]
    pub unsafe fn SetUpTestSuite() { FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_recompilation, false); }

    #[inline]
    pub unsafe fn TestDeoptimizeBinaryOp(this: *mut Self, binary_op: *const i8) {
        rt::large!(f_source_buffer, array_i8_80);
        SNPrintF(
            span_i8::new_i8_80(f_source_buffer),
            c"function f(x, y) { return x %s y; };".as_ptr(),
            rt::va!(binary_op),
        );
        let f_source = array_i8_80::data(f_source_buffer);
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        // Compile function f and collect to type feedback to insert binary op stub
        // call in the optimized code.
        FlagValue_i32::Set(&raw mut (*v8_flags.p()).minimum_invocations_before_optimization, 0);
        Self::CompileConstructorWithDeoptimizingValueOf(this);
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f_source);
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%PrepareFunctionForOptimization(X);%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f(8, new X());};".as_ptr());
        // Compile an optimized version of f.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"%OptimizeFunctionOnNextCall(f);f(7, new X());".as_ptr(),
        );
        rt::check!(
            !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                this as *const v8_TestWithIsolate
            )) || JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"deopt = true;var result = f(7, new X());".as_ptr(),
        );
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_vtable {
    pub destroy:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test),
    pub delete:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test),
    pub TearDown:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test),
    pub TestBody:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let f_source: *const i8 = c"function f(x, y) { return x + y; };".as_ptr();
        // Compile function f and collect to type feedback to insert binary op
        // stub call in the optimized code.
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'an X'};".as_ptr());
        v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f_source);
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a+', new X());};".as_ptr(),
        );
        // Compile an optimized version of f.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"%OptimizeFunctionOnNextCall(f);f('a+', new X());".as_ptr(),
        );
        rt::check!(
            !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                this as *const v8_TestWithIsolate
            )) || JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        v8_TestWithIsolate::RunJS(
            this as *mut v8_TestWithIsolate,
            c"deopt = true;var result = f('a+', new X());".as_ptr(),
        );
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        let result = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                this as *const TestWithContext,
            )))),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_TestWithIsolate::NewString(
                this as *mut v8_TestWithIsolate,
                c"result".as_ptr(),
            )),
        ));
        rt::check!(Value::IsString(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let mut utf8 = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut utf8, v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), result);
        let _utf8 = rt::guard(&raw mut utf8);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(c"a+an X".as_ptr(), String__Utf8Value::op_deref(&raw mut utf8)));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"a+an X\", *utf8)");
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_test_info_()
 {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f13a);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationADDString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    430,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                430,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                430,
            ),
            unique_ptr_f13a::release({
                *t_4.p() = __Cr_make_unique_4f7e_712_34f7e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADDString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        DeoptimizationDisableConcurrentRecompilationTest::TestDeoptimizeBinaryOp(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"+".as_ptr(),
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(15, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_31f6);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationADD".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                480,
            ),
            unique_ptr_31f6::release({
                *t_4.p() = make_unique_a109();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationADD_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        DeoptimizationDisableConcurrentRecompilationTest::TestDeoptimizeBinaryOp(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"-".as_ptr(),
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(-1, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85be);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationSUB".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    491,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                491,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                491,
            ),
            unique_ptr_85be::release({
                *t_4.p() = make_unique_18dd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationSUB_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        DeoptimizationDisableConcurrentRecompilationTest::TestDeoptimizeBinaryOp(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"*".as_ptr(),
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(56, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ccd3_accd3);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationMUL".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    502,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                502,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                502,
            ),
            __Cr_unique_ptr_ccd3_accd3::release({
                *t_4.p() = make_unique_9816();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMUL_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        DeoptimizationDisableConcurrentRecompilationTest::TestDeoptimizeBinaryOp(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"/".as_ptr(),
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(0, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d10);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationDIV".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    514,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                514,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                514,
            ),
            unique_ptr_3d10::release({
                *t_4.p() = __Cr_make_unique_d088_712_8d088();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationDIV_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        DeoptimizationDisableConcurrentRecompilationTest::TestDeoptimizeBinaryOp(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"%".as_ptr(),
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(7, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_17a1);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeBinaryOperationMOD".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    525,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                525,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                525,
            ),
            unique_ptr_17a1::release({
                *t_4.p() = make_unique_2999();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeBinaryOperationMOD_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let f_source: *const i8 = c"function f(x, y) { return x < y; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile function f and collect to type feedback to insert compare ic
            // call in the optimized code.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'b'};".as_ptr());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f_source);
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a', new X());};".as_ptr(),
            );
            // Compile an optimized version of f.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(f);f('a', new X());".as_ptr(),
            );
            rt::check!(
                !crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                    this as *const v8_TestWithIsolate
                )) || JSFunction::HasAttachedOptimizedCode(
                    DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
                ),
                V8_Fatal,
                c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
            );
            // Call f and force deoptimization while processing the comparison.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"deopt = true;var result = f('a', new X());".as_ptr(),
            );
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(1, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        rt::check!(
            Value::IsTrue(Local_Value::op_arrow(&MaybeLocal_Value::ToLocalChecked(
                &mut Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&TestWithContext::context(
                        this as *const TestWithContext
                    )))),
                    TestWithContext::context(this as *const TestWithContext),
                    Local_Value::new_String_(v8_TestWithIsolate::NewString(
                        this as *mut v8_TestWithIsolate,
                        c"result".as_ptr()
                    ))
                )
            ))),
            V8_Fatal,
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_11d0_211d0);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    535,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                535,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                535,
            ),
            __Cr_unique_ptr_11d0_211d0::release({
                *t_4.p() = __Cr_make_unique_44f6_712_044f6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeCompare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source: *const i8 = c"function f1(x) { return x.y; };".as_ptr();
        let g1_source: *const i8 = c"function g1(x) { x.y = 1; };".as_ptr();
        let f2_source: *const i8 = c"function f2(x, y) { return x[y]; };".as_ptr();
        let g2_source: *const i8 = c"function g2(x, y) { x[y] = 1; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(f1); };  return 13;});X.prototype.__defineSetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(g1); };});X.prototype.__defineGetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(f2); };  return 13;});X.prototype.__defineSetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(g2); };});".as_ptr());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f1_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, g1_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f2_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, g2_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".as_ptr());
            // Compile an optimized version of the functions.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(f1);f1(new X());".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(g1);g1(new X());".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".as_ptr(),
            );
            if crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                this as *const v8_TestWithIsolate,
            )) {
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f1".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g1".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f2".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g2".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"deopt = true;var result = f1(new X());g1(new X());f2(new X(), 'z');g2(new X(), 'z');".as_ptr(),
            );
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f1".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g1".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f2".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g2".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        CheckJsInt32(4, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(13, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90ed);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeLoadICStoreIC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    585,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                585,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                585,
            ),
            unique_ptr_90ed::release({
                *t_4.p() = make_unique_26df();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreIC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_vtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test),
    pub SetUp: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test),
    pub TearDown: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test),
    pub TestBody: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test),
    pub Setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_vtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test::dtor,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::ctor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut manual_gc_scope = rt::room!(ManualGCScope);
        ManualGCScope::ctor(&raw mut manual_gc_scope, v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source: *const i8 = c"function f1(x) { return x.y; };".as_ptr();
        let g1_source: *const i8 = c"function g1(x) { x.y = 1; };".as_ptr();
        let f2_source: *const i8 = c"function f2(x, y) { return x[y]; };".as_ptr();
        let g2_source: *const i8 = c"function g2(x, y) { x[y] = 1; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  g1(this);  return 13;});X.prototype.__defineSetter__('y', function () {  f2(this, 'z');});X.prototype.__defineGetter__('z', function () {  g2(this, 'z');});X.prototype.__defineSetter__('z', function () {  if (deopt) {    count++;    %DeoptimizeFunction(f1);    %DeoptimizeFunction(g1);    %DeoptimizeFunction(f2);    %DeoptimizeFunction(g2); };});".as_ptr());
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f1_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, g1_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, f2_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, g2_source);
            v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".as_ptr());
            // Compile an optimized version of the functions.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(f1);f1(new X());".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(g1);g1(new X());".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".as_ptr(),
            );
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".as_ptr(),
            );
            if crate::src::execution::isolate::Isolate::use_optimizer(v8_TestWithIsolate::i_isolate(
                this as *const v8_TestWithIsolate,
            )) {
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f1".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g1".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f2".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                rt::check!(
                    JSFunction::HasAttachedOptimizedCode(
                        DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g2".as_ptr())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                        IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(
                            this as *const v8_TestWithIsolate
                        ))
                    ),
                    V8_Fatal,
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            v8_TestWithIsolate::RunJS(
                this as *mut v8_TestWithIsolate,
                c"deopt = true;var result = f1(new X());".as_ptr(),
            );
        }
        v8_TestWithIsolate::InvokeMajorGC(
            this as *mut v8_TestWithIsolate,
            std::ptr::null_mut::<crate::src::execution::isolate::Isolate>(),
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f1".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g1".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"f2".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        rt::check!(
            !JSFunction::HasAttachedOptimizedCode(
                DeoptimizationTest::GetJSFunction(this as *mut DeoptimizationTest, c"g2".as_ptr())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
                IsolateForSandbox::new_Isolate(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate))
            ),
            V8_Fatal,
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        CheckJsInt32(1, c"count".as_ptr(), TestWithContext::context(this as *const TestWithContext));
        CheckJsInt32(13, c"result".as_ptr(), TestWithContext::context(this as *const TestWithContext));
    }
}

pub static DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_test_info_() {
    *DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df7b);
        string::ctor_0(
            t_1.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator_i8),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptimizeLoadICStoreICNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    673,
                );
                t_2.live()
            },
            GetTypeId_69fe(),
            SuiteApiResolver_908f::GetSetUpCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                673,
            ),
            SuiteApiResolver_908f::GetTearDownCaseOrSuite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                673,
            ),
            unique_ptr_df7b::release({
                *t_4.p() = make_unique_3176();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationDisableConcurrentRecompilationTest_DeoptimizeLoadICStoreICNested_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::dtor(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
}
