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

use crate::include::{v8_isolate, v8_primitive};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::NewStringType;
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure1Test,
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
    UniquePtrFuncNameInferenceTestStaticTest, UniquePtrFuncNameInferenceTestUpperCaseClassTest, UniquePtrI8Array,
    allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_ne};
use crate::src::base::vector::one_byte_vector;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::debug::debug::Debug;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::script;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_shared_function_info, is_string_heap_object};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedStringUnion};
use crate::src::objects::union::Union;
use crate::src::strings::string_search::search_string;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_func_name_inference_test;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithInternalIsolateMixinTestWithContext,
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{cmp_helper_streq, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl FuncNameInferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const FUNC_NAME_INFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn check_function_name(
        this: *mut Self,
        script: Local<Script>,
        func_pos_src: *const i8,
        ref_inferred_name: *const i8,
    ) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        // Get script source.
        let obj =
            DirectHandle::<Object>::from_direct_handle_js_function(Utils::open_direct_handle_script(
                Local::<Script>::deref(&raw const script),
            ));
        let shared_function = DirectHandle::<SharedFunctionInfo>::with_object(
            if is_shared_function_info(obj.deref_object()) {
                cast::<TaggedObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, Object>(obj.deref_object())
            } else {
                JSFunction::shared(
                    cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(obj.deref_object()).arrow(),
                )
            },
            isolate,
        );
        let i_script = Handle::<script::Script>::with_object(
            cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(SharedFunctionInfo::script(
                shared_function.arrow().arrow().arrow(),
            )),
            isolate,
        );
        check!(
            is_string_heap_object(script::Script::source(i_script.arrow().arrow()).base),
            c"IsString(i_script->source())"
        );
        let script_src = DirectHandle::<String>::with_object(
            cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(script::Script::source(
                i_script.arrow().arrow(),
            )),
            isolate,
        );
        // Find the position of a given func source substring in the source.
        let func_pos: i32 = {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let func_pos_str = one_byte_vector(func_pos_src);
            let mut script_content = rt::room!(FlatContent);
            String::get_flat_content(&raw mut script_content, script_src.arrow().arrow().arrow(), &raw const no_gc);
            search_string::<u8, u8>(
                isolate,
                FlatContent::to_one_byte_vector(&raw const script_content),
                func_pos_str,
                0,
            )
        };
        check_ne!(0, func_pos, c"0 != func_pos");
        // Obtain SharedFunctionInfo for the function.
        let shared_func_info = DirectHandle::<SharedFunctionInfo>::from_handle(cast::<
            Handle<Object>,
            Handle<SharedFunctionInfo>,
            SharedFunctionInfo,
            Object,
        >(
            Debug::find_innermost_containing_function_info(Isolate::debug(isolate), i_script, func_pos),
        ));
        // Verify inferred function name.
        rt::scoped!(
            UniquePtrI8Array,
            inferred_name = String::to_c_string(
                SharedFunctionInfo::inferred_name(shared_func_info.arrow().arrow().arrow()).arrow(),
                std::ptr::null_mut::<usize>()
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_streq(
                &raw mut gtest_ar,
                c"ref_inferred_name".as_ptr(),
                c"inferred_name.get()".as_ptr(),
                ref_inferred_name,
                inferred_name.get(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn compile(this: *mut Self, isolate: *mut v8_isolate::Isolate, src: *const i8) -> Local<Script> {
        MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                src,
                NewStringType::Normal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        ))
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
        type_info: std::ptr::null(),
        slots: FuncNameInferenceTestVtable {
            destroy: FuncNameInferenceTest::destroy,
            delete: |p0| unsafe {
                FuncNameInferenceTest::destroy(p0);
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
pub struct FuncNameInferenceTestGlobalPropertyTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestGlobalPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"fun1 = function() { return 1; }\nfun2 = function() { return 2; }\n".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestGlobalPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrFuncNameInferenceTestGlobalPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestGlobalPropertyTest>>(TestFactoryImplVtable::<FuncNameInferenceTestGlobalPropertyTest>::new_func_name_inference_test_global_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestGlobalPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_GLOBAL_PROPERTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestGlobalPropertyTestVtable {
        destroy: FuncNameInferenceTestGlobalPropertyTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestGlobalPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestGlobalPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestGlobalVarTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestGlobalVarTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"var fun1 = function() { return 1; }\nvar fun2 = function() { return 2; }\n".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_global_var_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestGlobalVarTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrFuncNameInferenceTestGlobalVarTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestGlobalVarTest>>(TestFactoryImplVtable::<FuncNameInferenceTestGlobalVarTest>::new_func_name_inference_test_global_var_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestGlobalVarTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_GLOBAL_VAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestGlobalVarTestVtable {
        destroy: FuncNameInferenceTestGlobalVarTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestGlobalVarTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestGlobalVarTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestLocalVarTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestLocalVarTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"function outer() {\n  var fun1 = function() { return 1; }\n  var fun2 = function() { return 2; }\n}"
                .as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_local_var_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestLocalVarTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LocalVar".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrFuncNameInferenceTestLocalVarTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestLocalVarTest>>(TestFactoryImplVtable::<FuncNameInferenceTestLocalVarTest>::new_func_name_inference_test_local_var_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestLocalVarTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_LOCAL_VAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestLocalVarTestVtable {
        destroy: FuncNameInferenceTestLocalVarTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestLocalVarTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestLocalVarTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestObjectPropertyTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestObjectPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"var obj = {\n  fun1: function() { return 1; },\n  fun2: class { constructor() { return 2; } }\n}"
                .as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.fun1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.fun2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_object_property_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestObjectPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                122,
            ),
            UniquePtrFuncNameInferenceTestObjectPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestObjectPropertyTest>>(TestFactoryImplVtable::<FuncNameInferenceTestObjectPropertyTest>::new_func_name_inference_test_object_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestObjectPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_OBJECT_PROPERTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestObjectPropertyTestVtable {
        destroy: FuncNameInferenceTestObjectPropertyTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestObjectPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestObjectPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestInConstructorTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestInConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function MyClass() {\n  this.method1 = function() { return 1; }\n  this.method2 = function() { return 2; }\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_in_constructor_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestInConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    135,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                135,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                135,
            ),
            UniquePtrFuncNameInferenceTestInConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestInConstructorTest>>(TestFactoryImplVtable::<FuncNameInferenceTestInConstructorTest>::new_func_name_inference_test_in_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestInConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_IN_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestInConstructorTestVtable {
        destroy: FuncNameInferenceTestInConstructorTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestInConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestInConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestFactoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function createMyObj() {\n  var obj = {};\n  obj.method1 = function() { return 1; }\n  obj.method2 = function() { return 2; }\n  return obj;\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.method2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestFactoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Factory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrFuncNameInferenceTestFactoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestFactoryTest>>(TestFactoryImplVtable::<FuncNameInferenceTestFactoryTest>::new_func_name_inference_test_factory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestFactoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_FACTORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestFactoryTestVtable {
        destroy: FuncNameInferenceTestFactoryTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestFactoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestFactoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestStaticTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestStaticTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function MyClass() {}\nMyClass.static1 = function() { return 1; }\nMyClass.static2 = function() { return 2; }\nMyClass.MyInnerClass = {}\nMyClass.MyInnerClass.static3 = function() { return 3; }\nMyClass.MyInnerClass.static4 = function() { return 4; }".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.static1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.static2".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"MyClass.MyInnerClass.static3".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"MyClass.MyInnerClass.static4".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_STATIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_static_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_STATIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestStaticTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Static".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrFuncNameInferenceTestStaticTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestStaticTest>>(
                    TestFactoryImplVtable::<FuncNameInferenceTestStaticTest>::new_func_name_inference_test_static_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestStaticTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_STATIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestStaticTestVtable {
        destroy: FuncNameInferenceTestStaticTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestStaticTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestStaticTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestPrototypeTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function MyClass() {}\nMyClass.prototype.method1 = function() { return 1; }\nMyClass.prototype.method2 = function() { return 2; }\nMyClass.MyInnerClass = function() {}\nMyClass.MyInnerClass.prototype.method3 = function() { return 3; }\nMyClass.MyInnerClass.prototype.method4 = function() { return 4; }".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"MyClass.MyInnerClass.method3".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"MyClass.MyInnerClass.method4".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_prototype_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Prototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrFuncNameInferenceTestPrototypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestPrototypeTest>>(TestFactoryImplVtable::<FuncNameInferenceTestPrototypeTest>::new_func_name_inference_test_prototype_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestPrototypeTestVtable {
        destroy: FuncNameInferenceTestPrototypeTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestPrototypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestPrototypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestObjectLiteralTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestObjectLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function MyClass() {}\nMyClass.prototype = {\n  method1: function() { return 1; },\n  method2: function() { return 2; } }".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_object_literal_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestObjectLiteralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                197,
            ),
            UniquePtrFuncNameInferenceTestObjectLiteralTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestObjectLiteralTest>>(TestFactoryImplVtable::<FuncNameInferenceTestObjectLiteralTest>::new_func_name_inference_test_object_literal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestObjectLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_OBJECT_LITERAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestObjectLiteralTestVtable {
        destroy: FuncNameInferenceTestObjectLiteralTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestObjectLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestObjectLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestUpperCaseClassTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestUpperCaseClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"'use strict';\nclass MyClass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 1".as_ptr(),
            c"MyClass".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 2".as_ptr(),
            c"MyClass.method".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_upper_case_class_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestUpperCaseClassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpperCaseClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    210,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                210,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                210,
            ),
            UniquePtrFuncNameInferenceTestUpperCaseClassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestUpperCaseClassTest>>(TestFactoryImplVtable::<FuncNameInferenceTestUpperCaseClassTest>::new_func_name_inference_test_upper_case_class_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestUpperCaseClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_UPPER_CASE_CLASS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestUpperCaseClassTestVtable {
        destroy: FuncNameInferenceTestUpperCaseClassTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestUpperCaseClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestUpperCaseClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestLowerCaseClassTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestLowerCaseClassTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"'use strict';\nclass myclass {\n  constructor() {\n    this.value = 1;\n  }\n  method() {\n    this.value = 2;\n  }\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 1".as_ptr(),
            c"myclass".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"this.value = 2".as_ptr(),
            c"myclass.method".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_lower_case_class_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestLowerCaseClassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LowerCaseClass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrFuncNameInferenceTestLowerCaseClassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestLowerCaseClassTest>>(TestFactoryImplVtable::<FuncNameInferenceTestLowerCaseClassTest>::new_func_name_inference_test_lower_case_class_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestLowerCaseClassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_LOWER_CASE_CLASS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestLowerCaseClassTestVtable {
        destroy: FuncNameInferenceTestLowerCaseClassTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestLowerCaseClassTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestLowerCaseClassTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAsParameterTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestAsParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function f1(a) { return a(); }\nfunction f2(a, b) { return a() + b(); }\nvar result1 = f1(function() { return 1; })\nvar result2 = f2(function() { return 2; }, function() { return 3; })".as_ptr());
        // Can't infer names here.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_as_parameter_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestAsParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrFuncNameInferenceTestAsParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestAsParameterTest>>(TestFactoryImplVtable::<FuncNameInferenceTestAsParameterTest>::new_func_name_inference_test_as_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestAsParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_AS_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestAsParameterTestVtable {
        destroy: FuncNameInferenceTestAsParameterTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestAsParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestAsParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleFuncsConditionalTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestMultipleFuncsConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"var x = 0;\nfun1 = x ?\n    function() { return 1; } :\n    function() { return 2; }".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"fun1".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_funcs_conditional_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestMultipleFuncsConditionalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleFuncsConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrFuncNameInferenceTestMultipleFuncsConditionalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestMultipleFuncsConditionalTest>>(TestFactoryImplVtable::<FuncNameInferenceTestMultipleFuncsConditionalTest>::new_func_name_inference_test_multiple_funcs_conditional_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestMultipleFuncsConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_CONDITIONAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestMultipleFuncsConditionalTestVtable {
        destroy: FuncNameInferenceTestMultipleFuncsConditionalTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestMultipleFuncsConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestMultipleFuncsConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleFuncsInLiteralTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestMultipleFuncsInLiteralTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"var x = 0;\nfunction MyClass() {}\nMyClass.prototype = {\n  method1: x ? function() { return 1; } :\n               function() { return 2; } }".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"MyClass.method1".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_funcs_in_literal_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestMultipleFuncsInLiteralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleFuncsInLiteral".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    271,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                271,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                271,
            ),
            UniquePtrFuncNameInferenceTestMultipleFuncsInLiteralTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestMultipleFuncsInLiteralTest>>(TestFactoryImplVtable::<FuncNameInferenceTestMultipleFuncsInLiteralTest>::new_func_name_inference_test_multiple_funcs_in_literal_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestMultipleFuncsInLiteralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_MULTIPLE_FUNCS_IN_LITERAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestMultipleFuncsInLiteralTestVtable {
        destroy: FuncNameInferenceTestMultipleFuncsInLiteralTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestMultipleFuncsInLiteralTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestMultipleFuncsInLiteralTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var b = function() {\n      var c = 1;\n      return;\n  };\n})();".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_anonymous_in_anonymous_closure1_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AnonymousInAnonymousClosure1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    285,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                285,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                285,
            ),
            UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestAnonymousInAnonymousClosure1Test>>(TestFactoryImplVtable::<FuncNameInferenceTestAnonymousInAnonymousClosure1Test>::new_func_name_inference_test_anonymous_in_anonymous_closure1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE1_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestAnonymousInAnonymousClosure1TestVtable {
        destroy: FuncNameInferenceTestAnonymousInAnonymousClosure1Test::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestAnonymousInAnonymousClosure1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestAnonymousInAnonymousClosure1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"(function() {\n  (function() {\n      var a = 1;\n      return;\n  })();\n  var c = 1;\n})();".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_anonymous_in_anonymous_closure2_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AnonymousInAnonymousClosure2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                302,
            ),
            UniquePtrFuncNameInferenceTestAnonymousInAnonymousClosure2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestAnonymousInAnonymousClosure2Test>>(TestFactoryImplVtable::<FuncNameInferenceTestAnonymousInAnonymousClosure2Test>::new_func_name_inference_test_anonymous_in_anonymous_closure2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestAnonymousInAnonymousClosure2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_ANONYMOUS_IN_ANONYMOUS_CLOSURE2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestAnonymousInAnonymousClosure2TestVtable {
        destroy: FuncNameInferenceTestAnonymousInAnonymousClosure2Test::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestAnonymousInAnonymousClosure2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestAnonymousInAnonymousClosure2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestNamedInAnonymousClosureTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestNamedInAnonymousClosureTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"var foo = function() {\n  (function named() {\n      var a = 1;\n  })();\n  var c = 1;\n  return;\n};"
                .as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return".as_ptr(),
            c"foo".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_named_in_anonymous_closure_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestNamedInAnonymousClosureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NamedInAnonymousClosure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    316,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                316,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                316,
            ),
            UniquePtrFuncNameInferenceTestNamedInAnonymousClosureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestNamedInAnonymousClosureTest>>(TestFactoryImplVtable::<FuncNameInferenceTestNamedInAnonymousClosureTest>::new_func_name_inference_test_named_in_anonymous_closure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestNamedInAnonymousClosureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_NAMED_IN_ANONYMOUS_CLOSURE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestNamedInAnonymousClosureTestVtable {
        destroy: FuncNameInferenceTestNamedInAnonymousClosureTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestNamedInAnonymousClosureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestNamedInAnonymousClosureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// See http://code.google.com/p/v8/issues/detail?id=380
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestIssue380Test {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestIssue380Test {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function a() {\nvar result = function(p,a,c,k,e,d){return p}(\"if blah blah\",62,1976,'a|b'.split('|'),0,{})\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return p".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_issue380_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestIssue380Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Issue380".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    331,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                331,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                331,
            ),
            UniquePtrFuncNameInferenceTestIssue380Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestIssue380Test>>(TestFactoryImplVtable::<FuncNameInferenceTestIssue380Test>::new_func_name_inference_test_issue380_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestIssue380Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_ISSUE380_TEST_VTABLE.0.0.slots as *const rt::Table;
        // See http://code.google.com/p/v8/issues/detail?id=380
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestIssue380TestVtable {
        destroy: FuncNameInferenceTestIssue380Test::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestIssue380Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestIssue380Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMultipleAssignmentsTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestMultipleAssignmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"var fun1 = fun2 = function () { return 1; }\nvar bar1 = bar2 = bar3 = function () { return 2; }\nfoo1 = foo2 = function () { return 3; }\nbaz1 = baz2 = baz3 = function () { return 4; }".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"fun2".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"bar3".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            c"foo2".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 4".as_ptr(),
            c"baz3".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_multiple_assignments_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestMultipleAssignmentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MultipleAssignments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrFuncNameInferenceTestMultipleAssignmentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestMultipleAssignmentsTest>>(TestFactoryImplVtable::<FuncNameInferenceTestMultipleAssignmentsTest>::new_func_name_inference_test_multiple_assignments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestMultipleAssignmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_MULTIPLE_ASSIGNMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestMultipleAssignmentsTestVtable {
        destroy: FuncNameInferenceTestMultipleAssignmentsTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestMultipleAssignmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestMultipleAssignmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAsConstructorParameterTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestAsConstructorParameterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function Foo() {}\nvar foo = new Foo(function() { return 1; })\nvar bar = new Foo(function() { return 2; }, function() { return 3; })".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 3".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_as_constructor_parameter_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestAsConstructorParameterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsConstructorParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrFuncNameInferenceTestAsConstructorParameterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestAsConstructorParameterTest>>(TestFactoryImplVtable::<FuncNameInferenceTestAsConstructorParameterTest>::new_func_name_inference_test_as_constructor_parameter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestAsConstructorParameterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_AS_CONSTRUCTOR_PARAMETER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestAsConstructorParameterTestVtable {
        destroy: FuncNameInferenceTestAsConstructorParameterTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestAsConstructorParameterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestAsConstructorParameterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestFactoryHashmapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function createMyObj() {\n  var obj = {};\n  obj[\"method1\"] = function() { return 1; }\n  obj[\"method2\"] = function() { return 2; }\n  return obj;\n}".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.method1".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.method2".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestFactoryHashmapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FactoryHashmap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrFuncNameInferenceTestFactoryHashmapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestFactoryHashmapTest>>(TestFactoryImplVtable::<FuncNameInferenceTestFactoryHashmapTest>::new_func_name_inference_test_factory_hashmap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestFactoryHashmapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapTestVtable {
        destroy: FuncNameInferenceTestFactoryHashmapTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestFactoryHashmapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestFactoryHashmapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapVariableTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestFactoryHashmapVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function createMyObj() {\n  var obj = {};\n  var methodName = \"method1\";\n  obj[methodName] = function() { return 1; }\n  methodName = \"method2\";\n  obj[methodName] = function() { return 2; }\n  return obj;\n}".as_ptr());
        // Can't infer function names statically.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_variable_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestFactoryHashmapVariableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FactoryHashmapVariable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrFuncNameInferenceTestFactoryHashmapVariableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestFactoryHashmapVariableTest>>(TestFactoryImplVtable::<FuncNameInferenceTestFactoryHashmapVariableTest>::new_func_name_inference_test_factory_hashmap_variable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestFactoryHashmapVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_VARIABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapVariableTestVtable {
        destroy: FuncNameInferenceTestFactoryHashmapVariableTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestFactoryHashmapVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestFactoryHashmapVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestFactoryHashmapConditionalTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestFactoryHashmapConditionalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"function createMyObj() {\n  var obj = {};\n  obj[0 ? \"method1\" : \"method2\"] = function() { return 1; }\n  return obj;\n}".as_ptr());
        // Can't infer the function name statically.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"obj.<computed>".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_factory_hashmap_conditional_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestFactoryHashmapConditionalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FactoryHashmapConditional".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    404,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                404,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                404,
            ),
            UniquePtrFuncNameInferenceTestFactoryHashmapConditionalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestFactoryHashmapConditionalTest>>(TestFactoryImplVtable::<FuncNameInferenceTestFactoryHashmapConditionalTest>::new_func_name_inference_test_factory_hashmap_conditional_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestFactoryHashmapConditionalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_FACTORY_HASHMAP_CONDITIONAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestFactoryHashmapConditionalTestVtable {
        destroy: FuncNameInferenceTestFactoryHashmapConditionalTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestFactoryHashmapConditionalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestFactoryHashmapConditionalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestGlobalAssignmentAndCallTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestGlobalAssignmentAndCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"var Foo = function() {\n  return 1;\n}();\nvar Baz = Bar = function() {\n  return 2;\n}".as_ptr(),
        );
        // The inferred name is empty, because this is an assignment of a result.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        // See MultipleAssignments test.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"Bar".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_global_assignment_and_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestGlobalAssignmentAndCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalAssignmentAndCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                418,
            ),
            UniquePtrFuncNameInferenceTestGlobalAssignmentAndCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestGlobalAssignmentAndCallTest>>(TestFactoryImplVtable::<FuncNameInferenceTestGlobalAssignmentAndCallTest>::new_func_name_inference_test_global_assignment_and_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestGlobalAssignmentAndCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_GLOBAL_ASSIGNMENT_AND_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestGlobalAssignmentAndCallTestVtable {
        destroy: FuncNameInferenceTestGlobalAssignmentAndCallTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestGlobalAssignmentAndCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestGlobalAssignmentAndCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestAssignmentAndCallTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestAssignmentAndCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"(function Enclosing() {\n  var Foo;\n  Foo = function() {\n    return 1;\n  }();\n  var Baz = Bar = function() {\n    return 2;\n  }\n})();".as_ptr());
        // The inferred name is empty, because this is an assignment of a result.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
        // See MultipleAssignments test.
        // TODO(2276): Lazy compiling the enclosing outer closure would yield
        // in "Enclosing.bar" being the inferred name here.
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2".as_ptr(),
            c"Bar".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_assignment_and_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestAssignmentAndCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssignmentAndCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                434,
            ),
            UniquePtrFuncNameInferenceTestAssignmentAndCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestAssignmentAndCallTest>>(TestFactoryImplVtable::<FuncNameInferenceTestAssignmentAndCallTest>::new_func_name_inference_test_assignment_and_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestAssignmentAndCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_ASSIGNMENT_AND_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestAssignmentAndCallTestVtable {
        destroy: FuncNameInferenceTestAssignmentAndCallTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestAssignmentAndCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestAssignmentAndCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"(function () {\n    var EventSource = function () { };\n    EventSource.prototype.addListener = function () {\n        return 2012;\n    };\n    this.PublicEventSource = EventSource;\n})();".as_ptr());
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2012".as_ptr(),
            c"EventSource.addListener".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_method_assignment_in_anonymous_function_call_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MethodAssignmentInAnonymousFunctionCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    455,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                455,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                455,
            ),
            UniquePtrFuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest>>(TestFactoryImplVtable::<FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest>::new_func_name_inference_test_method_assignment_in_anonymous_function_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_METHOD_ASSIGNMENT_IN_ANONYMOUS_FUNCTION_CALL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTestVtable {
        destroy: FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestMethodAssignmentInAnonymousFunctionCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestReturnAnonymousFunctionTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestReturnAnonymousFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"(function() {\n  function wrapCode() {\n    return function () {\n      return 2012;\n    };\n  };\n  var foo = 10;\n  function f() {\n    return wrapCode();\n  }\n  this.ref = f;\n})()".as_ptr());
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2012".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_return_anonymous_function_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestReturnAnonymousFunctionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReturnAnonymousFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    470,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                470,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                470,
            ),
            UniquePtrFuncNameInferenceTestReturnAnonymousFunctionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestReturnAnonymousFunctionTest>>(TestFactoryImplVtable::<FuncNameInferenceTestReturnAnonymousFunctionTest>::new_func_name_inference_test_return_anonymous_function_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestReturnAnonymousFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_RETURN_ANONYMOUS_FUNCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestReturnAnonymousFunctionTestVtable {
        destroy: FuncNameInferenceTestReturnAnonymousFunctionTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestReturnAnonymousFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestReturnAnonymousFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestIgnoreExtendsClauseTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestIgnoreExtendsClauseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(this as *mut FuncNameInferenceTest, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters), c"(function() {\n  var foo = {};\n  foo.C = class {}\n  class D extends foo.C {}\n  foo.bar = function() { return 1; };\n})()".as_ptr());
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 1".as_ptr(),
            c"foo.bar".as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_ignore_extends_clause_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestIgnoreExtendsClauseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IgnoreExtendsClause".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    490,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                490,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                490,
            ),
            UniquePtrFuncNameInferenceTestIgnoreExtendsClauseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestIgnoreExtendsClauseTest>>(TestFactoryImplVtable::<FuncNameInferenceTestIgnoreExtendsClauseTest>::new_func_name_inference_test_ignore_extends_clause_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestIgnoreExtendsClauseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_IGNORE_EXTENDS_CLAUSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestIgnoreExtendsClauseTestVtable {
        destroy: FuncNameInferenceTestIgnoreExtendsClauseTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestIgnoreExtendsClauseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestIgnoreExtendsClauseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuncNameInferenceTestParameterAndArrowTest {
    pub base: FuncNameInferenceTest,
}

impl FuncNameInferenceTestParameterAndArrowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let script = FuncNameInferenceTest::compile(
            this as *mut FuncNameInferenceTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            c"(function(param) {\n  (() => { return 2017 })();\n})()".as_ptr(),
        );
        MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        ));
        FuncNameInferenceTest::check_function_name(
            this as *mut FuncNameInferenceTest,
            script,
            c"return 2017".as_ptr(),
            rt::EMPTY.as_ptr(),
        );
    }
}

pub static FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_func_name_inference_test_parameter_and_arrow_test_test_info() {
    *FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFuncNameInferenceTestParameterAndArrowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FuncNameInferenceTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ParameterAndArrow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    505,
                );
                t_2.live()
            },
            get_type_id_func_name_inference_test(),
            SuiteApiResolver::<FuncNameInferenceTest>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                505,
            ),
            SuiteApiResolver::<FuncNameInferenceTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/func-name-inference-unittest.cc".as_ptr(),
                505,
            ),
            UniquePtrFuncNameInferenceTestParameterAndArrowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FuncNameInferenceTestParameterAndArrowTest>>(TestFactoryImplVtable::<FuncNameInferenceTestParameterAndArrowTest>::new_func_name_inference_test_parameter_and_arrow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FuncNameInferenceTestParameterAndArrowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FuncNameInferenceTest::construct(this as *mut FuncNameInferenceTest);
        *(this as *mut *const rt::Table) =
            &raw const FUNC_NAME_INFERENCE_TEST_PARAMETER_AND_ARROW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FuncNameInferenceTest::destroy(this as *mut FuncNameInferenceTest); }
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
    type_info: std::ptr::null(),
    slots: FuncNameInferenceTestParameterAndArrowTestVtable {
        destroy: FuncNameInferenceTestParameterAndArrowTest::destroy,
        delete: |p0| unsafe {
            FuncNameInferenceTestParameterAndArrowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FuncNameInferenceTestParameterAndArrowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
