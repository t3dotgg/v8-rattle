// Copyright 2011 the V8 project authors. All rights reserved.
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
// From test/unittests/parser/func-name-inference-unittest.cc

use std::ptr;
use crate::include::v8_primitive;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::NewStringType;
use crate::include::v8_script::Script;
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure1Test,
    UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure2Test,
    UniquePtrFuncNameInferenceTestAsConstructorParameterTest, UniquePtrFuncNameInferenceTestAsParameterTest,
    UniquePtrFuncNameInferenceTestAssignmentAndCallTest, UniquePtrFuncNameInferenceTestFactoryHashmapConditionalTest,
    UniquePtrFuncNameInferenceTestFactoryHashmapTest, UniquePtrFuncNameInferenceTestFactoryHashmapVariableTest,
    UniquePtrFuncNameInferenceTestFactoryTest, UniquePtrFuncNameInferenceTestGlobalAssignmentAndCallTest,
    UniquePtrFuncNameInferenceTestGlobalPropertyTest, UniquePtrFuncNameInferenceTestGlobalVarTest,
    UniquePtrFuncNameInferenceTestIgnoreExtendsClauseTest, UniquePtrFuncNameInferenceTestInConstructorTest,
    UniquePtrFuncNameInferenceTestIssue380Test, UniquePtrFuncNameInferenceTestLocalVarTest,
    UniquePtrFuncNameInferenceTestLowerCaseClassTest,
    UniquePtrFuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest,
    UniquePtrFuncNameInferenceTestMultipleAssignmentsTest, UniquePtrFuncNameInferenceTestMultipleFuncsConditionalTest,
    UniquePtrFuncNameInferenceTestMultipleFuncsInLiteralTest,
    UniquePtrFuncNameInferenceTestNamedInAnonymousClosureTest, UniquePtrFuncNameInferenceTestObjectLiteralTest,
    UniquePtrFuncNameInferenceTestObjectPropertyTest, UniquePtrFuncNameInferenceTestParameterAndArrowTest,
    UniquePtrFuncNameInferenceTestPrototypeTest, UniquePtrFuncNameInferenceTestReturnAnonymousFunctionTest,
    UniquePtrFuncNameInferenceTestStaticTest, UniquePtrFuncNameInferenceTestUpperCaseClassTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_ne};
use crate::src::base::vector::one_byte_vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_shared_function_info, is_string_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::Union;
use crate::src::strings::string_search::search_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_func_name_inference_test;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithNativeContext, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_streq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest {
    pub base: TestWithNativeContext,
}

rt::derives!(FuncNameInferenceTest, base: TestWithNativeContext);

impl FuncNameInferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn check_function_name(&self, script: Local<Script>, func_pos_src: Ptr<i8>, ref_inferred_name: Ptr<i8>) {
        let isolate = TestWithIsolate::i_isolate(self);
        // Get script source.
        let obj = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_function(
            Utils::open_direct_handle_script(script.deref()),
        );
        let shared_function = <DirectHandle<SharedFunctionInfo>>::with_object(
            if is_shared_function_info(obj.deref_object()) {
                cast::<SharedFunctionInfo, Object, _, Tagged<SharedFunctionInfo>>(obj.deref_object())
            } else {
                cast::<JSFunction, Object, _, Tagged<JSFunction>>(obj.deref_object()).shared()
            },
            isolate,
        );
        let i_script = Handle_2::with_object(
            cast::<script::Script, HeapObject, _, Tagged<script::Script>>(shared_function.script()),
            isolate,
        );
        check!(is_string_heap_object(i_script.source().base), c"IsString(i_script->source())");
        let script_src = <DirectHandle<String>>::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(i_script.source()),
            isolate,
        );
        // Find the position of a given func source substring in the source.
        let func_pos: i32 = {
            let no_gc = DisallowGarbageCollection::new();
            let func_pos_str = one_byte_vector(func_pos_src);
            rt::local!(FlatContent, mut script_content = script_src.get_flat_content(no_gc.p()));
            search_string(isolate, script_content.to_one_byte_vector(), func_pos_str, 0)
        };
        check_ne!(0, func_pos, c"0 != func_pos");
        // Obtain SharedFunctionInfo for the function.
        let shared_func_info = <DirectHandle<SharedFunctionInfo>>::from_handle(cast::<
            SharedFunctionInfo,
            Object,
            _,
            Handle_2<SharedFunctionInfo>,
        >(
            isolate.debug().find_innermost_containing_function_info(i_script, func_pos),
        ));
        // Verify inferred function name.
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            inferred_name = shared_func_info.inferred_name().to_c_string(Ptr::null())
        );
        expect_streq_2!(
            ref_inferred_name,
            inferred_name.get(),
            c"ref_inferred_name",
            c"inferred_name.get()",
            c"../../test/unittests/parser/func-name-inference-unittest.cc",
            77
        );
    }

    #[inline]
    pub unsafe fn compile(&self, isolate: Ptr<Isolate>, src: Ptr<i8>) -> Local<Script> {
        Ptr::to(&mut Script::compile(
            TestWithContext::v8_context(self),
            Ptr::to(&mut v8_primitive::String::new_from_utf8(isolate, src, NewStringType::Normal, -1))
                .to_local_checked(),
            Ptr::null(),
        ))
        .to_local_checked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_VTABLE: rt::Const<(rt::VTable<FuncNameInferenceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FuncNameInferenceTestVtable {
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
pub struct FuncNameInferenceTestGlobalPropertyTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestGlobalPropertyTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestGlobalPropertyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"fun1 = function() { return 1; }\nfun2 = function() { return 2; }\n".p(),
        );
        self.check_function_name(script, c"return 1".p(), c"fun1".p());
        self.check_function_name(script, c"return 2".p(), c"fun2".p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 88)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 88), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 88), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestGlobalPropertyTest>(TestFactoryImpl::<FuncNameInferenceTestGlobalPropertyTest>::new_func_name_inference_test_global_property_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestGlobalPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_GLOBAL_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestGlobalPropertyTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestGlobalPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestGlobalPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestGlobalPropertyTestVtable {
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
pub struct FuncNameInferenceTestGlobalVarTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestGlobalVarTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestGlobalVarTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"var fun1 = function() { return 1; }\nvar fun2 = function() { return 2; }\n".p(),
        );
        self.check_function_name(script, c"return 1".p(), c"fun1".p());
        self.check_function_name(script, c"return 2".p(), c"fun2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_global_var_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalVar".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    98,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                98,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                98,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestGlobalVarTest>(
                    TestFactoryImpl::<FuncNameInferenceTestGlobalVarTest>::new_func_name_inference_test_global_var_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestGlobalVarTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestGlobalVarTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestGlobalVarTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestGlobalVarTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestGlobalVarTestVtable {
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
pub struct FuncNameInferenceTestLocalVarTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestLocalVarTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestLocalVarTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"function outer() {\n  var fun1 = function() { return 1; }\n  var fun2 = function() { return 2; }\n}".p(),
        );
        self.check_function_name(script, c"return 1".p(), c"fun1".p());
        self.check_function_name(script, c"return 2".p(), c"fun2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_local_var_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"LocalVar".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestLocalVarTest>(
                    TestFactoryImpl::<FuncNameInferenceTestLocalVarTest>::new_func_name_inference_test_local_var_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestLocalVarTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestLocalVarTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestLocalVarTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestLocalVarTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestLocalVarTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestLocalVarTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestLocalVarTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestLocalVarTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestLocalVarTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestLocalVarTestVtable {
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
pub struct FuncNameInferenceTestObjectPropertyTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestObjectPropertyTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestObjectPropertyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"var obj = {\n  fun1: function() { return 1; },\n  fun2: class { constructor() { return 2; } }\n}".p(),
        );
        self.check_function_name(script, c"return 1".p(), c"obj.fun1".p());
        self.check_function_name(script, c"return 2".p(), c"obj.fun2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_object_property_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 122), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestObjectPropertyTest>(TestFactoryImpl::<FuncNameInferenceTestObjectPropertyTest>::new_func_name_inference_test_object_property_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestObjectPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestObjectPropertyTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestObjectPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestObjectPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestObjectPropertyTestVtable {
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
pub struct FuncNameInferenceTestInConstructorTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestInConstructorTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestInConstructorTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function MyClass() {\n  this.method1 = function() { return 1; }\n  this.method2 = function() { return 2; }\n}".p());
        self.check_function_name(script, c"return 1".p(), c"MyClass.method1".p());
        self.check_function_name(script, c"return 2".p(), c"MyClass.method2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_in_constructor_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"InConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 135), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestInConstructorTest>(TestFactoryImpl::<FuncNameInferenceTestInConstructorTest>::new_func_name_inference_test_in_constructor_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestInConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestInConstructorTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestInConstructorTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestInConstructorTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestInConstructorTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestInConstructorTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestInConstructorTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestInConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestInConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestInConstructorTestVtable {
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
pub struct FuncNameInferenceTestFactoryTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestFactoryTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestFactoryTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function createMyObj() {\n  var obj = {};\n  obj.method1 = function() { return 1; }\n  obj.method2 = function() { return 2; }\n  return obj;\n}".p());
        self.check_function_name(script, c"return 1".p(), c"obj.method1".p());
        self.check_function_name(script, c"return 2".p(), c"obj.method2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Factory".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    148,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                148,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                148,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestFactoryTest>(
                    TestFactoryImpl::<FuncNameInferenceTestFactoryTest>::new_func_name_inference_test_factory_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestFactoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestFactoryTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestFactoryTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestFactoryTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestFactoryTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestFactoryTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestFactoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestFactoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestFactoryTestVtable {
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
pub struct FuncNameInferenceTestStaticTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestStaticTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestStaticTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function MyClass() {}\nMyClass.static1 = function() { return 1; }\nMyClass.static2 = function() { return 2; }\nMyClass.MyInnerClass = {}\nMyClass.MyInnerClass.static3 = function() { return 3; }\nMyClass.MyInnerClass.static4 = function() { return 4; }".p());
        self.check_function_name(script, c"return 1".p(), c"MyClass.static1".p());
        self.check_function_name(script, c"return 2".p(), c"MyClass.static2".p());
        self.check_function_name(script, c"return 3".p(), c"MyClass.MyInnerClass.static3".p());
        self.check_function_name(script, c"return 4".p(), c"MyClass.MyInnerClass.static4".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_STATIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_static_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_STATIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Static".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    163,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                163,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                163,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestStaticTest>(
                    TestFactoryImpl::<FuncNameInferenceTestStaticTest>::new_func_name_inference_test_static_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestStaticTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_STATIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestStaticTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestStaticTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestStaticTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestStaticTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestStaticTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestStaticTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestStaticTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_STATIC_TEST_VTABLE: rt::Const<
    (rt::VTable<FuncNameInferenceTestStaticTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestStaticTestVtable {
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
pub struct FuncNameInferenceTestPrototypeTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestPrototypeTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestPrototypeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function MyClass() {}\nMyClass.prototype.method1 = function() { return 1; }\nMyClass.prototype.method2 = function() { return 2; }\nMyClass.MyInnerClass = function() {}\nMyClass.MyInnerClass.prototype.method3 = function() { return 3; }\nMyClass.MyInnerClass.prototype.method4 = function() { return 4; }".p());
        self.check_function_name(script, c"return 1".p(), c"MyClass.method1".p());
        self.check_function_name(script, c"return 2".p(), c"MyClass.method2".p());
        self.check_function_name(script, c"return 3".p(), c"MyClass.MyInnerClass.method3".p());
        self.check_function_name(script, c"return 4".p(), c"MyClass.MyInnerClass.method4".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_prototype_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Prototype".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    180,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                180,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                180,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestPrototypeTest>(
                    TestFactoryImpl::<FuncNameInferenceTestPrototypeTest>::new_func_name_inference_test_prototype_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestPrototypeTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestPrototypeTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestPrototypeTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestPrototypeTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestPrototypeTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestPrototypeTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestPrototypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestPrototypeTestVtable {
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
pub struct FuncNameInferenceTestObjectLiteralTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestObjectLiteralTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestObjectLiteralTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function MyClass() {}\nMyClass.prototype = {\n  method1: function() { return 1; },\n  method2: function() { return 2; } }".p());
        self.check_function_name(script, c"return 1".p(), c"MyClass.method1".p());
        self.check_function_name(script, c"return 2".p(), c"MyClass.method2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_object_literal_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ObjectLiteral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 197)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 197), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 197), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestObjectLiteralTest>(TestFactoryImpl::<FuncNameInferenceTestObjectLiteralTest>::new_func_name_inference_test_object_literal_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestObjectLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestObjectLiteralTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestObjectLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestObjectLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestObjectLiteralTestVtable {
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
pub struct FuncNameInferenceTestUpperCaseClassTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestUpperCaseClassTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestUpperCaseClassTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"'use strict';\nclass MyClass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".p());
        self.check_function_name(script, c"this.value = 1".p(), c"MyClass".p());
        self.check_function_name(script, c"this.value = 2".p(), c"MyClass.method".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_upper_case_class_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"UpperCaseClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 210)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 210), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 210), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestUpperCaseClassTest>(TestFactoryImpl::<FuncNameInferenceTestUpperCaseClassTest>::new_func_name_inference_test_upper_case_class_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestUpperCaseClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestUpperCaseClassTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestUpperCaseClassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestUpperCaseClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestUpperCaseClassTestVtable {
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
pub struct FuncNameInferenceTestLowerCaseClassTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestLowerCaseClassTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestLowerCaseClassTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"'use strict';\nclass myclass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".p());
        self.check_function_name(script, c"this.value = 1".p(), c"myclass".p());
        self.check_function_name(script, c"this.value = 2".p(), c"myclass.method".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_lower_case_class_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"LowerCaseClass".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 227)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 227), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestLowerCaseClassTest>(TestFactoryImpl::<FuncNameInferenceTestLowerCaseClassTest>::new_func_name_inference_test_lower_case_class_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestLowerCaseClassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestLowerCaseClassTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestLowerCaseClassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestLowerCaseClassTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestLowerCaseClassTestVtable {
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
pub struct FuncNameInferenceTestAsParameterTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestAsParameterTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestAsParameterTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function f1(a) { return a(); }\nfunction f2(a, b) { return a() + b(); }\nvar result1 = f1(function() { return 1; })\nvar result2 = f2(function() { return 2; }, function() { return 3; })".p());
        // Can't infer names here.
        self.check_function_name(script, c"return 1".p(), Ptr::new(rt::EMPTY.as_ptr()));
        self.check_function_name(script, c"return 2".p(), Ptr::new(rt::EMPTY.as_ptr()));
        self.check_function_name(script, c"return 3".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_as_parameter_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 244), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestAsParameterTest>(TestFactoryImpl::<FuncNameInferenceTestAsParameterTest>::new_func_name_inference_test_as_parameter_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestAsParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAsParameterTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestAsParameterTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestAsParameterTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestAsParameterTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestAsParameterTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestAsParameterTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestAsParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestAsParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestAsParameterTestVtable {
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
pub struct FuncNameInferenceTestMultipleFuncsConditionalTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestMultipleFuncsConditionalTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestMultipleFuncsConditionalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"var x = 0;\nfun1 = x ?\n    function() { return 1; } :\n    function() { return 2; }".p(),
        );
        self.check_function_name(script, c"return 1".p(), c"fun1".p());
        self.check_function_name(script, c"return 2".p(), c"fun1".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_funcs_conditional_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleFuncsConditional".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 259)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 259), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 259), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestMultipleFuncsConditionalTest>(TestFactoryImpl::<FuncNameInferenceTestMultipleFuncsConditionalTest>::new_func_name_inference_test_multiple_funcs_conditional_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestMultipleFuncsConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleFuncsConditionalTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestMultipleFuncsConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestMultipleFuncsConditionalTestVtable {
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
pub struct FuncNameInferenceTestMultipleFuncsInLiteralTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestMultipleFuncsInLiteralTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestMultipleFuncsInLiteralTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"var x = 0;\nfunction MyClass() {}\nMyClass.prototype = {\n  method1: x ? function() { return 1; } :\n               function() { return 2; } }".p());
        self.check_function_name(script, c"return 1".p(), c"MyClass.method1".p());
        self.check_function_name(script, c"return 2".p(), c"MyClass.method1".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_funcs_in_literal_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleFuncsInLiteral".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 271)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 271), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 271), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestMultipleFuncsInLiteralTest>(TestFactoryImpl::<FuncNameInferenceTestMultipleFuncsInLiteralTest>::new_func_name_inference_test_multiple_funcs_in_literal_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestMultipleFuncsInLiteralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleFuncsInLiteralTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestMultipleFuncsInLiteralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestMultipleFuncsInLiteralTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestMultipleFuncsInLiteralTestVtable {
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
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestAnonymousInAnonymousClosure1Test, base: FuncNameInferenceTest);

impl FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var b = function() {\n      var c = 1;\n      return;\n  };\n})();".p());
        self.check_function_name(script, c"return".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_anonymous_in_anonymous_closure1_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"AnonymousInAnonymousClosure1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 285)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 285), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 285), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure1Test>(TestFactoryImpl::<FuncNameInferenceTestAnonymousInAnonymousClosure1Test>::new_func_name_inference_test_anonymous_in_anonymous_closure1_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure1TestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test),
    pub setup:
        unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestAnonymousInAnonymousClosure1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestAnonymousInAnonymousClosure1TestVtable {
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
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestAnonymousInAnonymousClosure2Test, base: FuncNameInferenceTest);

impl FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var c = 1;\n})();".p(),
        );
        self.check_function_name(script, c"return".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_anonymous_in_anonymous_closure2_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"AnonymousInAnonymousClosure2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 302)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 302), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure2Test>(TestFactoryImpl::<FuncNameInferenceTestAnonymousInAnonymousClosure2Test>::new_func_name_inference_test_anonymous_in_anonymous_closure2_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure2TestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test),
    pub setup:
        unsafe fn(*mut FuncNameInferenceTestAnonymousInAnonymousClosure2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestAnonymousInAnonymousClosure2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestAnonymousInAnonymousClosure2TestVtable {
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
pub struct FuncNameInferenceTestNamedInAnonymousClosureTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestNamedInAnonymousClosureTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestNamedInAnonymousClosureTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"var foo = function() {\n  (function named() {\n      var a = 1;\n  })();\n  var c = 1;\n  return;\n};"
                .p(),
        );
        self.check_function_name(script, c"return".p(), c"foo".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_named_in_anonymous_closure_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"NamedInAnonymousClosure".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 316)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 316), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 316), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestNamedInAnonymousClosureTest>(TestFactoryImpl::<FuncNameInferenceTestNamedInAnonymousClosureTest>::new_func_name_inference_test_named_in_anonymous_closure_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestNamedInAnonymousClosureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestNamedInAnonymousClosureTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestNamedInAnonymousClosureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestNamedInAnonymousClosureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestNamedInAnonymousClosureTestVtable {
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

/// See http://code.google.com/p/v8/issues/detail?id=380
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestIssue380Test {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestIssue380Test, base: FuncNameInferenceTest);

impl FuncNameInferenceTestIssue380Test {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function a() {\nvar result = function(p,a,c,k,e,d){return p}(\"if blah blah\",62,1976,'a|b'.split('|'),0,{})\n}".p());
        self.check_function_name(script, c"return p".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_issue380_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Issue380".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    331,
                ))
                .0,
            ),
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                331,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".p(),
                331,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestIssue380Test>(
                    TestFactoryImpl::<FuncNameInferenceTestIssue380Test>::new_func_name_inference_test_issue380_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FuncNameInferenceTestIssue380Test {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_VTABLE));
        // See http://code.google.com/p/v8/issues/detail?id=380
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestIssue380TestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestIssue380Test),
    pub delete: unsafe fn(*mut FuncNameInferenceTestIssue380Test),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestIssue380Test),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestIssue380Test),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestIssue380Test),
    pub setup: unsafe fn(*mut FuncNameInferenceTestIssue380Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestIssue380TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestIssue380TestVtable {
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
pub struct FuncNameInferenceTestMultipleAssignmentsTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestMultipleAssignmentsTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestMultipleAssignmentsTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"var fun1 = fun2 = function () { return 1; }\nvar bar1 = bar2 = bar3 = function () { return 2; }\nfoo1 = foo2 = function () { return 3; }\nbaz1 = baz2 = baz3 = function () { return 4; }".p());
        self.check_function_name(script, c"return 1".p(), c"fun2".p());
        self.check_function_name(script, c"return 2".p(), c"bar3".p());
        self.check_function_name(script, c"return 3".p(), c"foo2".p());
        self.check_function_name(script, c"return 4".p(), c"baz3".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_assignments_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultipleAssignments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 343), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestMultipleAssignmentsTest>(TestFactoryImpl::<FuncNameInferenceTestMultipleAssignmentsTest>::new_func_name_inference_test_multiple_assignments_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestMultipleAssignmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleAssignmentsTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestMultipleAssignmentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestMultipleAssignmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestMultipleAssignmentsTestVtable {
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
pub struct FuncNameInferenceTestAsConstructorParameterTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestAsConstructorParameterTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestAsConstructorParameterTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function Foo() {}\nvar foo = new Foo(function() { return 1; })\nvar bar = new Foo(function() { return 2; }, function() { return 3; })".p());
        self.check_function_name(script, c"return 1".p(), Ptr::new(rt::EMPTY.as_ptr()));
        self.check_function_name(script, c"return 2".p(), Ptr::new(rt::EMPTY.as_ptr()));
        self.check_function_name(script, c"return 3".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_as_constructor_parameter_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"AsConstructorParameter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 358)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 358), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 358), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestAsConstructorParameterTest>(TestFactoryImpl::<FuncNameInferenceTestAsConstructorParameterTest>::new_func_name_inference_test_as_constructor_parameter_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestAsConstructorParameterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAsConstructorParameterTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestAsConstructorParameterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestAsConstructorParameterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestAsConstructorParameterTestVtable {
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
pub struct FuncNameInferenceTestFactoryHashmapTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestFactoryHashmapTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestFactoryHashmapTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function createMyObj() {\n  var obj = {};\n  obj[\"method1\"] = function() { return 1; }\n  obj[\"method2\"] = function() { return 2; }\n  return obj;\n}".p());
        self.check_function_name(script, c"return 1".p(), c"obj.method1".p());
        self.check_function_name(script, c"return 2".p(), c"obj.method2".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"FactoryHashmap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 371), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestFactoryHashmapTest>(TestFactoryImpl::<FuncNameInferenceTestFactoryHashmapTest>::new_func_name_inference_test_factory_hashmap_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestFactoryHashmapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestFactoryHashmapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapTestVtable {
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
pub struct FuncNameInferenceTestFactoryHashmapVariableTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestFactoryHashmapVariableTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestFactoryHashmapVariableTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function createMyObj() {\n  var obj = {};\n  var methodName = \"method1\";\n  obj[methodName] = function() { return 1; }\n  methodName = \"method2\";\n  obj[methodName] = function() { return 2; }\n  return obj;\n}".p());
        // Can't infer function names statically.
        self.check_function_name(script, c"return 1".p(), c"obj.<computed>".p());
        self.check_function_name(script, c"return 2".p(), c"obj.<computed>".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_variable_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"FactoryHashmapVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 386), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestFactoryHashmapVariableTest>(TestFactoryImpl::<FuncNameInferenceTestFactoryHashmapVariableTest>::new_func_name_inference_test_factory_hashmap_variable_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestFactoryHashmapVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapVariableTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestFactoryHashmapVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapVariableTestVtable {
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
pub struct FuncNameInferenceTestFactoryHashmapConditionalTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestFactoryHashmapConditionalTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestFactoryHashmapConditionalTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"function createMyObj() {\n  var obj = {};\n  obj[0 ? \"method1\" : \"method2\"] = function() { return 1; }\n  return obj;\n}".p());
        // Can't infer the function name statically.
        self.check_function_name(script, c"return 1".p(), c"obj.<computed>".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_conditional_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"FactoryHashmapConditional".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 404)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 404), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 404), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestFactoryHashmapConditionalTest>(TestFactoryImpl::<FuncNameInferenceTestFactoryHashmapConditionalTest>::new_func_name_inference_test_factory_hashmap_conditional_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestFactoryHashmapConditionalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapConditionalTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestFactoryHashmapConditionalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestFactoryHashmapConditionalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapConditionalTestVtable {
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
pub struct FuncNameInferenceTestGlobalAssignmentAndCallTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestGlobalAssignmentAndCallTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestGlobalAssignmentAndCallTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"var Foo = function() {\n  return 1;\n}();\nvar Baz = Bar = function() {\n  return 2;\n}".p(),
        );
        // The inferred name is empty, because this is an assignment of a result.
        self.check_function_name(script, c"return 1".p(), Ptr::new(rt::EMPTY.as_ptr()));
        // See MultipleAssignments test.
        self.check_function_name(script, c"return 2".p(), c"Bar".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_global_assignment_and_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"GlobalAssignmentAndCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 418), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestGlobalAssignmentAndCallTest>(TestFactoryImpl::<FuncNameInferenceTestGlobalAssignmentAndCallTest>::new_func_name_inference_test_global_assignment_and_call_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestGlobalAssignmentAndCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestGlobalAssignmentAndCallTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestGlobalAssignmentAndCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestGlobalAssignmentAndCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestGlobalAssignmentAndCallTestVtable {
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
pub struct FuncNameInferenceTestAssignmentAndCallTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestAssignmentAndCallTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestAssignmentAndCallTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"(function Enclosing() {\n  var Foo;\n  Foo = function() {\n    return 1;\n  }();\n  var Baz = Bar = function() {\n    return 2;\n  }\n})();".p());
        // The inferred name is empty, because this is an assignment of a result.
        self.check_function_name(script, c"return 1".p(), Ptr::new(rt::EMPTY.as_ptr()));
        // See MultipleAssignments test.
        // TODO(2276): Lazy compiling the enclosing outer closure would yield
        // in "Enclosing.bar" being the inferred name here.
        self.check_function_name(script, c"return 2".p(), c"Bar".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_assignment_and_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssignmentAndCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 434)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 434), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 434), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestAssignmentAndCallTest>(TestFactoryImpl::<FuncNameInferenceTestAssignmentAndCallTest>::new_func_name_inference_test_assignment_and_call_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestAssignmentAndCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAssignmentAndCallTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestAssignmentAndCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestAssignmentAndCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestAssignmentAndCallTestVtable {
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
pub struct FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"(function () {\n    var EventSource = function () { };\n    EventSource.prototype.addListener = function () {\n        return 2012;\n    };\n    this.PublicEventSource = EventSource;\n})();".p());
        self.check_function_name(script, c"return 2012".p(), c"EventSource.addListener".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_method_assignment_in_anonymous_function_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"MethodAssignmentInAnonymousFunctionCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 455)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 455), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 455), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest>(TestFactoryImpl::<FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest>::new_func_name_inference_test_method_assignment_in_anonymous_function_call_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest),
    pub setup: unsafe fn(
        *mut FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTestVtable {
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
pub struct FuncNameInferenceTestReturnAnonymousFunctionTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestReturnAnonymousFunctionTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestReturnAnonymousFunctionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"(function() {\n  function wrapCode() {\n    return function () {\n      return 2012;\n    };\n  };\n  var foo = 10;\n  function f() {\n    return wrapCode();\n  }\n  this.ref = f;\n})()".p());
        Ptr::to(&mut script.run(TestWithContext::v8_context(self))).to_local_checked();
        self.check_function_name(script, c"return 2012".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_return_anonymous_function_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReturnAnonymousFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 470)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 470), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 470), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestReturnAnonymousFunctionTest>(TestFactoryImpl::<FuncNameInferenceTestReturnAnonymousFunctionTest>::new_func_name_inference_test_return_anonymous_function_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestReturnAnonymousFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestReturnAnonymousFunctionTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestReturnAnonymousFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestReturnAnonymousFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestReturnAnonymousFunctionTestVtable {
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
pub struct FuncNameInferenceTestIgnoreExtendsClauseTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestIgnoreExtendsClauseTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestIgnoreExtendsClauseTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self), c"(function() {\n  var foo = {};\n  foo.C = class {}\n  class D extends foo.C {}\n  foo.bar = function() { return 1; };\n})()".p());
        Ptr::to(&mut script.run(TestWithContext::v8_context(self))).to_local_checked();
        self.check_function_name(script, c"return 1".p(), c"foo.bar".p());
    }
}

pub static FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_ignore_extends_clause_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"IgnoreExtendsClause".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 490)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 490), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 490), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestIgnoreExtendsClauseTest>(TestFactoryImpl::<FuncNameInferenceTestIgnoreExtendsClauseTest>::new_func_name_inference_test_ignore_extends_clause_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestIgnoreExtendsClauseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestIgnoreExtendsClauseTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestIgnoreExtendsClauseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestIgnoreExtendsClauseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestIgnoreExtendsClauseTestVtable {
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
pub struct FuncNameInferenceTestParameterAndArrowTest {
    pub base: FuncNameInferenceTest,
}

rt::derives!(FuncNameInferenceTestParameterAndArrowTest, base: FuncNameInferenceTest);

impl FuncNameInferenceTestParameterAndArrowTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let script = self.compile(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            c"(function(param) {\n  (() => { return 2017 })();\n})()".p(),
        );
        Ptr::to(&mut script.run(TestWithContext::v8_context(self))).to_local_checked();
        self.check_function_name(script, c"return 2017".p(), Ptr::new(rt::EMPTY.as_ptr()));
    }
}

pub static FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_parameter_and_arrow_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FuncNameInferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ParameterAndArrow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 505)).0), get_type_id_func_name_inference_test(), SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 505), SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(c"../../test/unittests/parser/func-name-inference-unittest.cc".p(), 505), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFuncNameInferenceTestParameterAndArrowTest>(TestFactoryImpl::<FuncNameInferenceTestParameterAndArrowTest>::new_func_name_inference_test_parameter_and_arrow_test())).0).release().cast())
    };
}

impl FuncNameInferenceTestParameterAndArrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FuncNameInferenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FuncNameInferenceTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestParameterAndArrowTestVtable {
    pub destroy: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest),
    pub delete: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest),
    pub set_up: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest),
    pub tear_down: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest),
    pub test_body: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest),
    pub setup: unsafe fn(*mut FuncNameInferenceTestParameterAndArrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_VTABLE: rt::Const<(
    rt::VTable<FuncNameInferenceTestParameterAndArrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FuncNameInferenceTestParameterAndArrowTestVtable {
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
