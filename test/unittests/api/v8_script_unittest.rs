// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-script-unittest.cc

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::{strcmp, strncmp};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::FixedArray;
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_promise::PromiseState;
use crate::include::v8_script::{
    BufferPolicy, CachedData, ConsumeCodeCacheTask, ExternalSourceStream, Module, NoCacheReason, Script,
    ScriptCompiler, ScriptCompilerSource, ScriptStreamingTask, ScriptType, StreamedSource, StreamedSourceEncoding,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_ptr_wrap_iter_4;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapI32VectorUniquePtr, eq};
use crate::lib::memory::{
    DefaultDeleteArray, UniquePtrArray, UniquePtrCompileHintsTestCompileHintsMagicCommentAfterCommentsTest,
    UniquePtrCompileHintsTestCompileHintsMagicCommentBasicTest,
    UniquePtrCompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest,
    UniquePtrCompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest,
    UniquePtrCompileHintsTestCompileHintsMagicCommentInvalidTest,
    UniquePtrCompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest,
    UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest,
    UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest,
    UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest,
    UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentTest,
    UniquePtrCompileHintsTestConsumeCompileHintsForArrowFunctionsTest,
    UniquePtrCompileHintsTestConsumeCompileHintsTest, UniquePtrCompileHintsTestStreamingCompileHintsMagicTest,
    UniquePtrCompileHintsTestStreamingCompileHintsTest, UniquePtrI32VectorDefaultDelete,
    UniquePtrScriptTestCompileAndDeserializeHistogramsTest, UniquePtrScriptTestCompileHintsMagicCommentInvalid2Test,
    UniquePtrScriptTestGetEmptyStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetMixedStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetMultipleStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetSingleStalledTopLevelAwaitMessageTest, UniquePtrScriptTestGetSourceMappingUrlFromCommentTest,
    UniquePtrScriptTestIgnoreOriginSourceMapEmptyStringTest,
    UniquePtrScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest,
    UniquePtrScriptTestProduceCompileHintsForArrowFunctionsTest, UniquePtrScriptTestProduceCompileHintsTest,
    UniquePtrScriptTestUnboundScriptPositionTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::{add_str_copy, string};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::lib::memory::make_unique_cached_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_compile_hints_test, get_type_id_script_test,
};
use crate::test_::unittests::test_utils::{
    CountersMode, StreamerThread, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn value_equals_string(isolate: Ptr<Isolate>, lhs: Local<Value>, rhs: Ptr<i8>) -> bool {
    check!(!lhs.base.is_empty(), c"!lhs.IsEmpty()");
    check!(lhs.is_string(), c"lhs->IsString()");
    rt::object!(utf8_lhs = Utf8Value::construct(isolate, lhs));
    strcmp(rhs.raw(), (*utf8_lhs).deref_mut().raw()) == 0
}

pub unsafe fn from_v8_string(ret: Ptr<string>, isolate: Ptr<Isolate>, str_: Local<String>) {
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::from_local(str_)));
    *ret.m() = string::with_value((*utf8).deref_mut(), rt::zeroed!(allocator<i8>));
}

pub unsafe fn resolve_to_top_level_await(
    context: Local<Context>,
    specifier: Local<String>,
    assertions: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::get_current();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(specifier),
            0,
            0,
            false,
            -1,
            Local::new(),
            false,
            false,
            true,
            Local::new()
        )
    );
    rt::object!(specifier_string = Utf8Value::construct(isolate, Local::from_local(specifier)));
    rt::scoped!(string, source_string = string::with_value(c"const promise = new Promise((resolve, reject) => {\n  if (should_resolve) {\n    resolve();\n  }\n});\nawait promise;\n".p(), rt::zeroed!(allocator<i8>)));
    if strncmp((*specifier_string).deref_mut().raw(), c"stall".as_ptr(), 5) == 0 {
        rt::object!(string, t = add_str_copy(c"const should_resolve = false;\n".p(), source_string.p()));
        source_string.assign_move(t);
    } else if strncmp((*specifier_string).deref_mut().raw(), c"resolve".as_ptr(), 7) == 0 {
        rt::object!(string, t = add_str_copy(c"const should_resolve = true;\n".p(), source_string.p()));
        source_string.assign_move(t);
    } else {
        unreachable!();
    }
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(
            Ptr::to(&mut String::new_from_utf8(isolate, source_string.c_str(), NewStringType::Normal, -1))
                .to_local_checked(),
            origin,
            Ptr::null(),
            Ptr::null()
        )
    );
    let res = ScriptCompiler::compile_module(
        isolate,
        source.p(),
        ScriptCompiler::NO_COMPILE_OPTIONS,
        NoCacheReason::NoCacheNoReason,
    );
    res
}

pub unsafe fn resolve_to_top_level_await_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    resolve_to_top_level_await(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest {
    pub base: TestWithContext,
}

rt::derives!(ScriptTest, base: TestWithContext);

impl ScriptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCRIPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn test_get_stalled_top_level_await_message(
        &self,
        source_str: Ptr<i8>,
        expected_stalled: Ptr<vector<string, allocator<string>>>,
    ) {
        let _iscope = rt::scoped(IsolateScope::new(TestWithIsolate::isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"root.mjs".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, source_str),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let root = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        check!(
            root.instantiate_module_2(context, Some(resolve_to_top_level_await_plain), None)
                .from_maybe(Ptr::to(&mut false)),
            c"root->InstantiateModule(context, ResolveToTopLevelAwait) .FromMaybe(false)"
        );
        let promise = Ptr::to(&mut root.evaluate(context)).to_local_checked().as__2();
        TestWithIsolate::isolate(self).perform_microtask_checkpoint();
        check_eq!((if expected_stalled.size() > 0 { PromiseState::Pending } else { PromiseState::Fulfilled }), promise.state(), c"expected_stalled.size() > 0 ? v8::Promise::PromiseState::kPending : v8::Promise::PromiseState::kFulfilled == promise->State()");
        rt::object!(
            pair<LocalVector<Module>, LocalVector<Message>>,
            parts = root.get_stalled_top_level_await_messages(TestWithIsolate::isolate(self))
        );
        let stalled_modules = parts.first.p();
        let stalled_messages = parts.second.p();
        check_eq!(
            expected_stalled.size(),
            stalled_modules.size(),
            c"expected_stalled.size() == stalled_modules.size()"
        );
        check_eq!(
            expected_stalled.size(),
            stalled_messages.size(),
            c"expected_stalled.size() == stalled_messages.size()"
        );
        let mut i: usize = 0;
        while i < expected_stalled.size() {
            let message = *stalled_messages.index(i);
            let _cmp: bool = {
                rt::object!(string, t = from_v8_string(TestWithIsolate::isolate(self), message.get()));
                cmp_eq_impl_str(c"Top-level await promise never resolved".p(), t)
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"Top-level await promise never resolved\" == from_v8_string(isolate(), message->Get())"
            );
            let _cmp: bool = {
                let a = expected_stalled.index_mut(i);
                rt::object!(
                    string,
                    t = from_v8_string(TestWithIsolate::isolate(self), message.get_script_resource_name().as_string())
                );
                cmp_eq_impl_string_2(a, t)
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"expected_stalled[i] == from_v8_string(isolate(), message->GetScriptResourceName().As<String>())"
            );
            let _cmp: bool = {
                let mut t = rt::room!(MaybeLocal<String>);
                rt::object!(
                    string,
                    t_2 = from_v8_string(
                        TestWithIsolate::isolate(self),
                        ({
                            t = message.get_source_line(context);
                            t.p()
                        })
                        .to_local_checked()
                    )
                );
                cmp_eq_impl_str(c"await promise;".p(), t_2)
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"await promise;\" == from_v8_string(isolate(), message->GetSourceLine(context).ToLocalChecked())"
            );
            check_eq!(
                7,
                message.get_line_number(context).to_checked(),
                c"7 == message->GetLineNumber(context).ToChecked()"
            );
            check_eq!(
                0,
                message.get_start_column_with_context(context).to_checked(),
                c"0 == message->GetStartColumn(context).ToChecked()"
            );
            check_eq!(
                1,
                message.get_end_column_with_context(context).to_checked(),
                c"1 == message->GetEndColumn(context).ToChecked()"
            );
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestVtable {
    pub destroy: unsafe fn(*mut ScriptTest),
    pub delete: unsafe fn(*mut ScriptTest),
    pub set_up: unsafe fn(*mut ScriptTest),
    pub tear_down: unsafe fn(*mut ScriptTest),
    pub test_body: unsafe fn(*mut ScriptTest),
    pub setup: unsafe fn(*mut ScriptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_VTABLE: rt::Const<(rt::VTable<ScriptTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestVtable {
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
pub struct CompileHintsTest {
    pub base: ScriptTest,
}

rt::derives!(CompileHintsTest, base: ScriptTest);

impl CompileHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(COMPILE_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }

    #[inline]
    pub unsafe fn produce_compile_hints_helper(
        &self,
        ret: Ptr<vector<i32, allocator<i32>>>,
        sources: initializer_list<Ptr<i8>>,
    ) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let mut top_level_script = Local::<Script>::new();
        let mut first = true;
        for source in rt::values(sources.begin(), sources.end()) {
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, source),
                    origin,
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                script_source.p(),
                ScriptCompiler::PRODUCE_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            if first {
                top_level_script = script;
                first = false;
            }
            let result = script.run(self.v8_context());
            expect_false_2!(
                result.is_empty(),
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"result.IsEmpty()",
                140
            );
        }
        top_level_script.get_compile_hints_collector().get_compile_hints(
            ret,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
    }

    #[inline]
    pub unsafe fn function_is_compiled(&self, name: Ptr<i8>) -> bool {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, name),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(self.v8_context());
        let function = cast::<JSFunction, Object, _, Handle_2<JSFunction>>(Utils::open_handle_data(
            result.to_local_checked().deref().cast(),
        ));
        let builtin = function.code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))).builtin_id();
        builtin != builtin::CompileLazy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTest),
    pub delete: unsafe fn(*mut CompileHintsTest),
    pub set_up: unsafe fn(*mut CompileHintsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTest),
    pub test_body: unsafe fn(*mut CompileHintsTest),
    pub setup: unsafe fn(*mut CompileHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_VTABLE: rt::Const<(rt::VTable<CompileHintsTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestVtable {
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
pub struct ScriptTestUnboundScriptPositionTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestUnboundScriptPositionTest, base: ScriptTest);

impl ScriptTestUnboundScriptPositionTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"var foo;".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        expect_true!(
            value_equals_string(TestWithIsolate::isolate(self), script.get_unbound_script().get_script_name(), url),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"ValueEqualsString( isolate(), script->GetUnboundScript()->GetScriptName(), url)",
            176
        );
        let unbound_script = script.get_unbound_script();
        let line_number = unbound_script.get_line_number(0);
        expect_eq!(
            Ptr::to(&mut 13),
            line_number.p(),
            i32,
            i32,
            c"13",
            c"line_number",
            c"../../test/unittests/api/v8-script-unittest.cc",
            180
        );
        let column_number = unbound_script.get_column_number(0);
        expect_eq_2!(
            Ptr::to(&mut 0),
            column_number.p(),
            i32,
            i32,
            c"0",
            c"column_number",
            c"../../test/unittests/api/v8-script-unittest.cc",
            182
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"UnboundScriptPosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 167)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 167), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 167), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestUnboundScriptPositionTest>(TestFactoryImpl::<ScriptTestUnboundScriptPositionTest>::new_script_test_unbound_script_position_test())).0).release().cast())
    };
}

impl ScriptTestUnboundScriptPositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCRIPT_TEST_UNBOUND_SCRIPT_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestUnboundScriptPositionTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestUnboundScriptPositionTest),
    pub delete: unsafe fn(*mut ScriptTestUnboundScriptPositionTest),
    pub set_up: unsafe fn(*mut ScriptTestUnboundScriptPositionTest),
    pub tear_down: unsafe fn(*mut ScriptTestUnboundScriptPositionTest),
    pub test_body: unsafe fn(*mut ScriptTestUnboundScriptPositionTest),
    pub setup: unsafe fn(*mut ScriptTestUnboundScriptPositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_UNBOUND_SCRIPT_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestUnboundScriptPositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestUnboundScriptPositionTestVtable {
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
pub struct ScriptTestGetSourceMappingUrlFromCommentTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestGetSourceMappingUrlFromCommentTest, base: ScriptTest);

impl ScriptTestGetSourceMappingUrlFromCommentTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"var foo;\n//# sourceMappingURL=foo.js.map".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            from_v8_string(
                t.p(),
                TestWithIsolate::isolate(self),
                script.get_unbound_script().get_source_mapping_url().as_string(),
            );
            EqHelper::compare::<[i8; 11], string, ()>(
                gtest_ar.p(),
                c"\"foo.js.map\"".p(),
                c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())".p(),
                Ptr::new(rt::literal(b"foo.js.map\0")),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = gtest_message::Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/v8-script-unittest.cc".p(),
                    198,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_script_test_get_source_mapping_url_from_comment_test_test_info() {
    *SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetSourceMappingUrlFromComment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 185)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 185), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 185), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestGetSourceMappingUrlFromCommentTest>(TestFactoryImpl::<ScriptTestGetSourceMappingUrlFromCommentTest>::new_script_test_get_source_mapping_url_from_comment_test())).0).release().cast())
    };
}

impl ScriptTestGetSourceMappingUrlFromCommentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetSourceMappingUrlFromCommentTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest),
    pub delete: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest),
    pub set_up: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest),
    pub tear_down: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest),
    pub test_body: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest),
    pub setup: unsafe fn(*mut ScriptTestGetSourceMappingUrlFromCommentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestGetSourceMappingUrlFromCommentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestGetSourceMappingUrlFromCommentTestVtable {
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
pub struct ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest, base: ScriptTest);

impl ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        let api_source_map = c"http://override/foo.js.map".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::from_local(TestWithIsolate::new_string(self, api_source_map)),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"var foo;\n//# sourceMappingURL=foo.js.map".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            from_v8_string(
                t.p(),
                TestWithIsolate::isolate(self),
                script.get_unbound_script().get_source_mapping_url().as_string(),
            );
            EqHelper::compare::<_, string, ()>(
                gtest_ar.p(),
                c"api_source_map".p(),
                c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())".p(),
                api_source_map.p(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = gtest_message::Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/v8-script-unittest.cc".p(),
                    216,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_origin_source_map_overrides_source_mapping_url_comment_test_test_info() {
    *SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"OriginSourceMapOverridesSourceMappingUrlComment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 201), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest>(TestFactoryImpl::<ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest>::new_script_test_origin_source_map_overrides_source_mapping_url_comment_test())).0).release().cast())
    };
}

impl ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest),
    pub delete: unsafe fn(*mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest),
    pub set_up: unsafe fn(*mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest),
    pub tear_down: unsafe fn(*mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest),
    pub test_body: unsafe fn(*mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest),
    pub setup: unsafe fn(
        *mut ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTestVtable {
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
pub struct ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestIgnoreOriginSourceMapEmptyStringTest, base: ScriptTest);

impl ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        let api_source_map = Ptr::new(rt::EMPTY.as_ptr());
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::from_local(TestWithIsolate::new_string(self, api_source_map)),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, c"var foo;\n//# sourceMappingURL=foo.js.map".p()),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            from_v8_string(
                t.p(),
                TestWithIsolate::isolate(self),
                script.get_unbound_script().get_source_mapping_url().as_string(),
            );
            EqHelper::compare::<[i8; 11], string, ()>(
                gtest_ar.p(),
                c"\"foo.js.map\"".p(),
                c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())".p(),
                Ptr::new(rt::literal(b"foo.js.map\0")),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = gtest_message::Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/api/v8-script-unittest.cc".p(),
                    234,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_ignore_origin_source_map_empty_string_test_test_info() {
    *SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"IgnoreOriginSourceMapEmptyString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 219)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 219), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 219), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestIgnoreOriginSourceMapEmptyStringTest>(TestFactoryImpl::<ScriptTestIgnoreOriginSourceMapEmptyStringTest>::new_script_test_ignore_origin_source_map_empty_string_test())).0).release().cast())
    };
}

impl ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestIgnoreOriginSourceMapEmptyStringTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest),
    pub delete: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest),
    pub set_up: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest),
    pub tear_down: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest),
    pub test_body: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest),
    pub setup: unsafe fn(*mut ScriptTestIgnoreOriginSourceMapEmptyStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestIgnoreOriginSourceMapEmptyStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestIgnoreOriginSourceMapEmptyStringTestVtable {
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
pub struct ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestGetSingleStalledTopLevelAwaitMessageTest, base: ScriptTest);

impl ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(&self) {
        self.test_get_stalled_top_level_await_message(
            c"import 'stall.mjs';".p(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([string::with_value(c"stall.mjs".p(), rt::zeroed!(allocator<i8>))]).0,
                )))
                .0,
            ),
        );
    }
}

pub static SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_single_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetSingleStalledTopLevelAwaitMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 237), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestGetSingleStalledTopLevelAwaitMessageTest>(TestFactoryImpl::<ScriptTestGetSingleStalledTopLevelAwaitMessageTest>::new_script_test_get_single_stalled_top_level_await_message_test())).0).release().cast())
    };
}

impl ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetSingleStalledTopLevelAwaitMessageTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest),
    pub delete: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest),
    pub set_up: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest),
    pub tear_down: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest),
    pub test_body: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest),
    pub setup: unsafe fn(*mut ScriptTestGetSingleStalledTopLevelAwaitMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestGetSingleStalledTopLevelAwaitMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestGetSingleStalledTopLevelAwaitMessageTestVtable {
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
pub struct ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestGetMultipleStalledTopLevelAwaitMessageTest, base: ScriptTest);

impl ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(&self) {
        self.test_get_stalled_top_level_await_message(
            c"import 'stall.mjs';\nimport 'stall_2.mjs';\nimport 'stall_3.mjs';\nimport 'stall_4.mjs';\n".p(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"stall.mjs".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"stall_2.mjs".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"stall_3.mjs".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"stall_4.mjs".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                )))
                .0,
            ),
        );
    }
}

pub static SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_multiple_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetMultipleStalledTopLevelAwaitMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 241)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 241), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 241), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestGetMultipleStalledTopLevelAwaitMessageTest>(TestFactoryImpl::<ScriptTestGetMultipleStalledTopLevelAwaitMessageTest>::new_script_test_get_multiple_stalled_top_level_await_message_test())).0).release().cast())
    };
}

impl ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetMultipleStalledTopLevelAwaitMessageTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest),
    pub delete: unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest),
    pub set_up: unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest),
    pub tear_down: unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest),
    pub test_body: unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest),
    pub setup:
        unsafe fn(*mut ScriptTestGetMultipleStalledTopLevelAwaitMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestGetMultipleStalledTopLevelAwaitMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestGetMultipleStalledTopLevelAwaitMessageTestVtable {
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
pub struct ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestGetMixedStalledTopLevelAwaitMessageTest, base: ScriptTest);

impl ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(&self) {
        self.test_get_stalled_top_level_await_message(
            c"import 'stall.mjs';\nimport 'resolve.mjs';\nimport 'stall_2.mjs';\nimport 'resolve.mjs';\n".p(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"stall.mjs".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"stall_2.mjs".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                )))
                .0,
            ),
        );
    }
}

pub static SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_mixed_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetMixedStalledTopLevelAwaitMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 250)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 250), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 250), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestGetMixedStalledTopLevelAwaitMessageTest>(TestFactoryImpl::<ScriptTestGetMixedStalledTopLevelAwaitMessageTest>::new_script_test_get_mixed_stalled_top_level_await_message_test())).0).release().cast())
    };
}

impl ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetMixedStalledTopLevelAwaitMessageTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest),
    pub delete: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest),
    pub set_up: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest),
    pub tear_down: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest),
    pub test_body: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest),
    pub setup: unsafe fn(*mut ScriptTestGetMixedStalledTopLevelAwaitMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestGetMixedStalledTopLevelAwaitMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestGetMixedStalledTopLevelAwaitMessageTestVtable {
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
pub struct ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestGetEmptyStalledTopLevelAwaitMessageTest, base: ScriptTest);

impl ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(&self) {
        self.test_get_stalled_top_level_await_message(
            c"import 'resolve.mjs';\nimport 'resolve_2.mjs';\nimport 'resolve_3.mjs';\n".p(),
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
    }
}

pub static SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_empty_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetEmptyStalledTopLevelAwaitMessage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 259)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 259), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 259), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestGetEmptyStalledTopLevelAwaitMessageTest>(TestFactoryImpl::<ScriptTestGetEmptyStalledTopLevelAwaitMessageTest>::new_script_test_get_empty_stalled_top_level_await_message_test())).0).release().cast())
    };
}

impl ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetEmptyStalledTopLevelAwaitMessageTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest),
    pub delete: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest),
    pub set_up: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest),
    pub tear_down: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest),
    pub test_body: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest),
    pub setup: unsafe fn(*mut ScriptTestGetEmptyStalledTopLevelAwaitMessageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestGetEmptyStalledTopLevelAwaitMessageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestGetEmptyStalledTopLevelAwaitMessageTestVtable {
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
pub struct ScriptTestProduceCompileHintsTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestProduceCompileHintsTest, base: ScriptTest);

impl ScriptTestProduceCompileHintsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let code = c"function lazy1() {} function lazy2() {} lazy1();".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        // Test producing compile hints.
        {
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                script_source.p(),
                ScriptCompiler::PRODUCE_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            {
                rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
                expect_eq_2!(
                    Ptr::to(&mut 0),
                    Ptr::to(&mut compile_hints.size()),
                    u32,
                    usize,
                    c"0u",
                    c"compile_hints.size()",
                    c"../../test/unittests/api/v8-script-unittest.cc",
                    284
                );
            }
            let context = Context::make(
                TestWithIsolate::isolate(self),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            let result = script.run(context);
            expect_false!(
                result.is_empty(),
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"result.IsEmpty()",
                289
            );
            {
                rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
                expect_eq!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut compile_hints.size()),
                    u32,
                    usize,
                    c"1u",
                    c"compile_hints.size()",
                    c"../../test/unittests/api/v8-script-unittest.cc",
                    293
                );
                expect_eq_2!(
                    Ptr::to(&mut 14),
                    compile_hints.index_mut(0),
                    i32,
                    i32,
                    c"14",
                    c"compile_hints[0]",
                    c"../../test/unittests/api/v8-script-unittest.cc",
                    294
                );
            }
            // The previous data is still there if we retrieve compile hints again.
            {
                rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
                expect_eq!(
                    Ptr::to(&mut 1),
                    Ptr::to(&mut compile_hints.size()),
                    u32,
                    usize,
                    c"1u",
                    c"compile_hints.size()",
                    c"../../test/unittests/api/v8-script-unittest.cc",
                    301
                );
                expect_eq_2!(
                    Ptr::to(&mut 14),
                    compile_hints.index_mut(0),
                    i32,
                    i32,
                    c"14",
                    c"compile_hints[0]",
                    c"../../test/unittests/api/v8-script-unittest.cc",
                    302
                );
            }
            // Call the other lazy function and retrieve compile hints again.
            let code2 = c"lazy2();".p();
            rt::scoped!(
                ScriptCompilerSource,
                script_source2 = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, code2),
                    origin,
                    Ptr::null(),
                    Ptr::null()
                )
            );
            let script2 = Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                script_source2.p(),
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            let result2 = script2.run(context);
            expect_false!(
                result2.is_empty(),
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"result2.IsEmpty()",
                313
            );
            rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
            expect_eq!(
                Ptr::to(&mut 2),
                Ptr::to(&mut compile_hints.size()),
                u32,
                usize,
                c"2u",
                c"compile_hints.size()",
                c"../../test/unittests/api/v8-script-unittest.cc",
                317
            );
            expect_eq!(
                Ptr::to(&mut 14),
                compile_hints.index_mut(0),
                i32,
                i32,
                c"14",
                c"compile_hints[0]",
                c"../../test/unittests/api/v8-script-unittest.cc",
                318
            );
            expect_eq_2!(
                Ptr::to(&mut 34),
                compile_hints.index_mut(1),
                i32,
                i32,
                c"34",
                c"compile_hints[1]",
                c"../../test/unittests/api/v8-script-unittest.cc",
                319
            );
        }
        // Test that compile hints are not produced unless the relevant compile option
        // is set.
        let nohints_code = c"function nohints_lazy1() {} function nohints_lazy2() {} nohints_lazy1();".p();
        rt::scoped!(
            ScriptCompilerSource,
            nohints_script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, nohints_code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            nohints_script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        {
            rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut compile_hints.size()),
                u32,
                usize,
                c"0u",
                c"compile_hints.size()",
                c"../../test/unittests/api/v8-script-unittest.cc",
                338
            );
        }
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 343);
        rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut compile_hints.size()),
            u32,
            usize,
            c"0u",
            c"compile_hints.size()",
            c"../../test/unittests/api/v8-script-unittest.cc",
            347
        );
    }
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_script_test_produce_compile_hints_test_test_info() {
    *SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ProduceCompileHints".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/api/v8-script-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    267,
                ))
                .0,
            ),
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".p(),
                267,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".p(),
                267,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrScriptTestProduceCompileHintsTest>(
                    TestFactoryImpl::<ScriptTestProduceCompileHintsTest>::new_script_test_produce_compile_hints_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ScriptTestProduceCompileHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestProduceCompileHintsTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestProduceCompileHintsTest),
    pub delete: unsafe fn(*mut ScriptTestProduceCompileHintsTest),
    pub set_up: unsafe fn(*mut ScriptTestProduceCompileHintsTest),
    pub tear_down: unsafe fn(*mut ScriptTestProduceCompileHintsTest),
    pub test_body: unsafe fn(*mut ScriptTestProduceCompileHintsTest),
    pub setup: unsafe fn(*mut ScriptTestProduceCompileHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestProduceCompileHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestProduceCompileHintsTestVtable {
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
pub struct ScriptTestProduceCompileHintsForArrowFunctionsTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestProduceCompileHintsForArrowFunctionsTest, base: ScriptTest);

impl ScriptTestProduceCompileHintsForArrowFunctionsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let code = c"lazy1 = () => {}; (() => { lazy2 = () => {} })()".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        // Test producing compile hints.
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        {
            rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut compile_hints.size()),
                u32,
                usize,
                c"0u",
                c"compile_hints.size()",
                c"../../test/unittests/api/v8-script-unittest.cc",
                369
            );
        }
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 374);
        {
            rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
            expect_eq_2!(
                Ptr::to(&mut 0),
                Ptr::to(&mut compile_hints.size()),
                u32,
                usize,
                c"0u",
                c"compile_hints.size()",
                c"../../test/unittests/api/v8-script-unittest.cc",
                378
            );
        }
        // Call one of the lazy functions and retrieve compile hints again.
        let code2 = c"lazy1();".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source2 = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code2),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script2 = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source2.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result2 = script2.run(context);
        expect_false!(result2.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result2.IsEmpty()", 389);
        {
            rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
            expect_eq!(
                Ptr::to(&mut 1),
                Ptr::to(&mut compile_hints.size()),
                u32,
                usize,
                c"1u",
                c"compile_hints.size()",
                c"../../test/unittests/api/v8-script-unittest.cc",
                393
            );
            expect_eq_2!(
                Ptr::to(&mut 8),
                compile_hints.index_mut(0),
                i32,
                i32,
                c"8",
                c"compile_hints[0]",
                c"../../test/unittests/api/v8-script-unittest.cc",
                394
            );
        }
        // Call the other lazy function and retrieve the compile hints again.
        let code3 = c"lazy2();".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source3 = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code3),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script3 = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source3.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result3 = script3.run(context);
        expect_false!(result3.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result3.IsEmpty()", 405);
        rt::object!(vector<i32, allocator<i32>>, compile_hints = script.get_compile_hints_collector().get_compile_hints(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self)));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut compile_hints.size()),
            u32,
            usize,
            c"2u",
            c"compile_hints.size()",
            c"../../test/unittests/api/v8-script-unittest.cc",
            409
        );
        expect_eq!(
            Ptr::to(&mut 8),
            compile_hints.index_mut(0),
            i32,
            i32,
            c"8",
            c"compile_hints[0]",
            c"../../test/unittests/api/v8-script-unittest.cc",
            410
        );
        expect_eq_2!(
            Ptr::to(&mut 35),
            compile_hints.index_mut(1),
            i32,
            i32,
            c"35",
            c"compile_hints[1]",
            c"../../test/unittests/api/v8-script-unittest.cc",
            411
        );
    }
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_produce_compile_hints_for_arrow_functions_test_test_info() {
    *SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"ProduceCompileHintsForArrowFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 352)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 352), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 352), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestProduceCompileHintsForArrowFunctionsTest>(TestFactoryImpl::<ScriptTestProduceCompileHintsForArrowFunctionsTest>::new_script_test_produce_compile_hints_for_arrow_functions_test())).0).release().cast())
    };
}

impl ScriptTestProduceCompileHintsForArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestProduceCompileHintsForArrowFunctionsTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest),
    pub delete: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest),
    pub set_up: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest),
    pub tear_down: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest),
    pub test_body: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest),
    pub setup: unsafe fn(*mut ScriptTestProduceCompileHintsForArrowFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestProduceCompileHintsForArrowFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestProduceCompileHintsForArrowFunctionsTestVtable {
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

pub unsafe fn compile_hints_callback_plain(p0: i32, p1: *mut rt::c_void) -> bool {
    compile_hints_callback(p0, Ptr::new(p1))
}

pub unsafe fn compile_hints_callback(position: i32, data: Ptr<rt::c_void>) -> bool {
    let hints = data.cast::<vector<i32, allocator<i32>>>();
    !eq_wrap_iter(find_ptr_wrap_iter_4(hints.begin_mut(), hints.end_mut(), position), hints.end_mut())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestConsumeCompileHintsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestConsumeCompileHintsTest, base: CompileHintsTest);

impl CompileHintsTestConsumeCompileHintsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        rt::object!(vector<i32, allocator<i32>>, mut compile_hints = self.produce_compile_hints_helper(initializer_list::of(&[c"function lazy1() {} function lazy2() {}".p(), c"lazy1()".p()])));
        {
            let code = c"function func1() {} function func2() {}".p();
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin_and_callback(
                    TestWithIsolate::new_string(self, code),
                    origin,
                    Some(compile_hints_callback_plain),
                    compile_hints.p().cast()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                script_source.p(),
                ScriptCompiler::CONSUME_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            let result = script.run(context);
            expect_false_2!(
                result.is_empty(),
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"result.IsEmpty()",
                447
            );
        }
        expect_true!(
            self.function_is_compiled(c"func1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func1\")",
            450
        );
        expect_false_2!(
            self.function_is_compiled(c"func2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func2\")",
            451
        );
    }
}

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_consume_compile_hints_test_test_info() {
    *COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConsumeCompileHints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 423)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 423), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 423), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestConsumeCompileHintsTest>(TestFactoryImpl::<CompileHintsTestConsumeCompileHintsTest>::new_compile_hints_test_consume_compile_hints_test())).0).release().cast())
    };
}

impl CompileHintsTestConsumeCompileHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestConsumeCompileHintsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest),
    pub delete: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest),
    pub setup: unsafe fn(*mut CompileHintsTestConsumeCompileHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestConsumeCompileHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestConsumeCompileHintsTestVtable {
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
pub struct CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestConsumeCompileHintsForArrowFunctionsTest, base: CompileHintsTest);

impl CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        rt::object!(vector<i32, allocator<i32>>, mut compile_hints = self.produce_compile_hints_helper(initializer_list::of(&[c"lazy1 = (a, b, c) => {}; lazy2 = () => {}".p(), c"lazy1()".p()])));
        {
            let code = c"func1 = (a, b, c) => {}; func2 = () => {}".p();
            rt::scoped!(
                ScriptCompilerSource,
                script_source = ScriptCompilerSource::with_origin_and_callback(
                    TestWithIsolate::new_string(self, code),
                    origin,
                    Some(compile_hints_callback_plain),
                    compile_hints.p().cast()
                )
            );
            let script = Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                script_source.p(),
                ScriptCompiler::CONSUME_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            let result = script.run(context);
            expect_false_2!(
                result.is_empty(),
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"result.IsEmpty()",
                478
            );
        }
        expect_true!(
            self.function_is_compiled(c"func1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func1\")",
            481
        );
        expect_false_2!(
            self.function_is_compiled(c"func2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func2\")",
            482
        );
    }
}

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_consume_compile_hints_for_arrow_functions_test_test_info() {
    *COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConsumeCompileHintsForArrowFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 454)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 454), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestConsumeCompileHintsForArrowFunctionsTest>(TestFactoryImpl::<CompileHintsTestConsumeCompileHintsForArrowFunctionsTest>::new_compile_hints_test_consume_compile_hints_for_arrow_functions_test())).0).release().cast())
    };
}

impl CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestConsumeCompileHintsForArrowFunctionsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest),
    pub delete: unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest),
    pub setup:
        unsafe fn(*mut CompileHintsTestConsumeCompileHintsForArrowFunctionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestConsumeCompileHintsForArrowFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestConsumeCompileHintsForArrowFunctionsTestVtable {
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
pub struct CompileHintsTestStreamingCompileHintsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestStreamingCompileHintsTest, base: CompileHintsTest);

impl CompileHintsTestStreamingCompileHintsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        rt::object!(vector<i32, allocator<i32>>, mut compile_hints = self.produce_compile_hints_helper(initializer_list::of(&[c"function lazy1() {} function lazy2() {}".p(), c"lazy1()".p()])));
        // Consume compile hints.
        let mut chunks: [Ptr<i8>; 2] = [c"function func1() {} function func2() {}".p(), Ptr::null()];
        rt::object!(
            source = StreamedSource::construct_external_source_stream(
                unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<TestSourceStream, default_delete<TestSourceStream>>>(
                        TestSourceStream::new(chunks.p().cast())
                    ))
                    .0
                )),
                StreamedSourceEncoding::ONE_BYTE
            )
        );
        rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(TestWithIsolate::isolate(self), source, ScriptType::Classic, ScriptCompiler::CONSUME_COMPILE_HINTS, Some(compile_hints_callback_plain), compile_hints.p().cast())));
        // TestSourceStream::get_more_data won't block, so it's OK to just join the
        // background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        task.reset_ptr(Ptr::null());
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            full_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                TestSourceStream::full_source_string(chunks.p().cast())
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile_streamed_source(
            self.v8_context(),
            source,
            TestWithIsolate::new_string(self, full_source.get()),
            origin,
        ))
        .to_local_checked();
        let result = script.run(self.v8_context());
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 525);
        expect_true!(
            self.function_is_compiled(c"func1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func1\")",
            527
        );
        expect_false_2!(
            self.function_is_compiled(c"func2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func2\")",
            528
        );
    }
}

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_streaming_compile_hints_test_test_info() {
    *COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StreamingCompileHints".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 485)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 485), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 485), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestStreamingCompileHintsTest>(TestFactoryImpl::<CompileHintsTestStreamingCompileHintsTest>::new_compile_hints_test_streaming_compile_hints_test())).0).release().cast())
    };
}

impl CompileHintsTestStreamingCompileHintsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestStreamingCompileHintsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest),
    pub delete: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest),
    pub setup: unsafe fn(*mut CompileHintsTestStreamingCompileHintsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestStreamingCompileHintsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestStreamingCompileHintsTestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentBasicTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentBasicTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentBasicTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"//# allFunctionsCalledOnLoad\nfunction f1() {}\nlet f2 = function() { }".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 552);
        expect_true!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            554
        );
        expect_true_2!(
            self.function_is_compiled(c"f2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f2\")",
            555
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_basic_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 531)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 531), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 531), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentBasicTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentBasicTest>::new_compile_hints_test_compile_hints_magic_comment_basic_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentBasicTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest),
    pub setup: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentBasicTestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"//# allFunctionsCalledOnLoad\nf1 = () => {};\nclass C { f2() { } set f3(x) { } }\no = { get f4() { } };\n".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 580);
        expect_true!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            581
        );
        expect_true!(
            self.function_is_compiled(c"C.prototype.f2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"C.prototype.f2\")",
            582
        );
        expect_true!(
            self.function_is_compiled(c"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled( \"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set\")",
            584
        );
        expect_true_2!(
            self.function_is_compiled(c"Object.getOwnPropertyDescriptor(o, 'f4').get".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"Object.getOwnPropertyDescriptor(o, 'f4').get\")",
            586
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_different_function_types_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentDifferentFunctionTypes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 558)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 558), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 558), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest>::new_compile_hints_test_compile_hints_magic_comment_different_function_types_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"function f1() {}\n//# allFunctionsCalledOnLoad\nfunction f2() {}".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 610);
        expect_false!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            612
        );
        // Compile hint between functions is not picked up.
        expect_false_2!(
            self.function_is_compiled(c"f2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f2\")",
            614
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_between_functions_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentBetweenFunctions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 589)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 589), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 589), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest>::new_compile_hints_test_compile_hints_magic_comment_between_functions_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentInvalidTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentInvalidTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentInvalidTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        // Not a valid compile
        // hint.
        // Not a valid compile hint.
        let code = c"//# allFunctionsCalledOnLoadAndSomeStuffAfter\n//@ allFunctionsCalledOnLoad\nfunction f1() {}".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 639);
        // Retrieve the function object for f1.
        expect_false_2!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            642
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_invalid_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentInvalid".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 617)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 617), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 617), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentInvalidTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentInvalidTest>::new_compile_hints_test_compile_hints_magic_comment_invalid_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentInvalidTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentInvalidTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest),
    pub setup:
        unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentInvalidTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentInvalidTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentInvalidTestVtable {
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

/// Regression test for https://issues.chromium.org/issues/351876778 , repurposed
/// for the per-function version, since the per-file version no longer has the
/// "value" field which could be two byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestCompileHintsMagicCommentInvalid2Test {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestCompileHintsMagicCommentInvalid2Test, base: ScriptTest);

impl ScriptTestCompileHintsMagicCommentInvalid2Test {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Two byte character
        let code = c"//# functionsCalledOnLoad=π\nfunction f1() {}".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false_2!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 668);
    }
}

pub static SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_compile_hints_magic_comment_invalid2_test_test_info() {
    *SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentInvalid2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 648)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 648), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 648), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestCompileHintsMagicCommentInvalid2Test>(TestFactoryImpl::<ScriptTestCompileHintsMagicCommentInvalid2Test>::new_script_test_compile_hints_magic_comment_invalid2_test())).0).release().cast())
    };
}

impl ScriptTestCompileHintsMagicCommentInvalid2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_VTABLE));
        // Regression test for https://issues.chromium.org/issues/351876778 , repurposed
        // for the per-function version, since the per-file version no longer has the
        // "value" field which could be two byte.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestCompileHintsMagicCommentInvalid2TestVtable {
    pub destroy: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test),
    pub delete: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test),
    pub set_up: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test),
    pub tear_down: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test),
    pub test_body: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test),
    pub setup: unsafe fn(*mut ScriptTestCompileHintsMagicCommentInvalid2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestCompileHintsMagicCommentInvalid2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestCompileHintsMagicCommentInvalid2TestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"//# allFunctionsCalledOnLoad\nfunction f1() {}".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        // Not enabling the magic comment with compile options!
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 689);
        expect_false_2!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            691
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_not_enabled_by_compile_options_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentNotEnabledByCompileOptions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 671)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 671), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 671), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest>::new_compile_hints_test_compile_hints_magic_comment_not_enabled_by_compile_options_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTestVtable {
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
pub struct CompileHintsTestStreamingCompileHintsMagicTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestStreamingCompileHintsMagicTest, base: CompileHintsTest);

impl CompileHintsTestStreamingCompileHintsMagicTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        // Consume compile hints.
        let mut chunks: [Ptr<i8>; 5] = [
            c"//# allFunctionsCalled".p(),
            c"OnLoad\n".p(),
            c"function func1() {} function fu".p(),
            c"nc2() {}".p(),
            Ptr::null(),
        ];
        rt::object!(
            source = StreamedSource::construct_external_source_stream(
                unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<_, unique_ptr<TestSourceStream, default_delete<TestSourceStream>>>(
                        TestSourceStream::new(chunks.p().cast())
                    ))
                    .0
                )),
                StreamedSourceEncoding::ONE_BYTE
            )
        );
        rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(TestWithIsolate::isolate(self), source, ScriptType::Classic, ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT, None, Ptr::null())));
        // TestSourceStream::get_more_data won't block, so it's OK to just join the
        // background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        task.reset_ptr(Ptr::null());
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            full_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                TestSourceStream::full_source_string(chunks.p().cast())
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile_streamed_source(
            self.v8_context(),
            source,
            TestWithIsolate::new_string(self, full_source.get()),
            origin,
        ))
        .to_local_checked();
        let result = script.run(self.v8_context());
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 727);
        expect_true!(
            self.function_is_compiled(c"func1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func1\")",
            729
        );
        expect_true_2!(
            self.function_is_compiled(c"func2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"func2\")",
            730
        );
    }
}

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_streaming_compile_hints_magic_test_test_info() {
    *COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"StreamingCompileHintsMagic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 694)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 694), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 694), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestStreamingCompileHintsMagicTest>(TestFactoryImpl::<CompileHintsTestStreamingCompileHintsMagicTest>::new_compile_hints_test_streaming_compile_hints_magic_test())).0).release().cast())
    };
}

impl CompileHintsTestStreamingCompileHintsMagicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestStreamingCompileHintsMagicTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest),
    pub delete: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest),
    pub set_up: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest),
    pub test_body: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest),
    pub setup: unsafe fn(*mut CompileHintsTestStreamingCompileHintsMagicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestStreamingCompileHintsMagicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestStreamingCompileHintsMagicTestVtable {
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
pub struct CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsMagicCommentAfterCommentsTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"// a single-line comment\n/* a multi-\nline comment */\n// another single-line comment\n//# allFunctionsCalledOnLoad\nfunction f1() {}".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 757);
        expect_true_2!(
            self.function_is_compiled(c"f1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"f1\")",
            759
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_after_comments_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsMagicCommentAfterComments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 733)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 733), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsMagicCommentAfterCommentsTest>(TestFactoryImpl::<CompileHintsTestCompileHintsMagicCommentAfterCommentsTest>::new_compile_hints_test_compile_hints_magic_comment_after_comments_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentAfterCommentsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest),
    pub setup:
        unsafe fn(*mut CompileHintsTestCompileHintsMagicCommentAfterCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsMagicCommentAfterCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentAfterCommentsTestVtable {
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
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsPerFunctionMagicCommentTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        let code = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}".p();
        //                        ^ function position
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 786);
        expect_true!(
            self.function_is_compiled(c"test_function_1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_1\")",
            788
        );
        expect_true_2!(
            self.function_is_compiled(c"test_function_2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_2\")",
            789
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsPerFunctionMagicComment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 762)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 762), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 762), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentTest>(TestFactoryImpl::<CompileHintsTestCompileHintsPerFunctionMagicCommentTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest),
    pub setup:
        unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsPerFunctionMagicCommentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentTestVtable {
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
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        let code = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=0GkF\nfunction test_function_1(test_param1) {}\nfunction test_function_2(test_param1) {}\nfunction test_function_3(test_param1) {}\nfunction test_function_4(test_param1) {}\nfunction test_function_5(test_param1) {}\nfunction test_function_6(test_param1) {}\nfunction test_function_7(test_param1) {}\n".p();
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 819);
        expect_true!(
            self.function_is_compiled(c"test_function_3".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_3\")",
            821
        );
        expect_true!(
            self.function_is_compiled(c"test_function_5".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_5\")",
            822
        );
        expect_false!(
            self.function_is_compiled(c"test_function_1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_1\")",
            824
        );
        expect_false!(
            self.function_is_compiled(c"test_function_2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_2\")",
            825
        );
        expect_false!(
            self.function_is_compiled(c"test_function_4".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_4\")",
            826
        );
        expect_false!(
            self.function_is_compiled(c"test_function_6".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_6\")",
            827
        );
        expect_false_2!(
            self.function_is_compiled(c"test_function_7".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_7\")",
            828
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_some_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsPerFunctionMagicCommentSome".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 792), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest>(TestFactoryImpl::<CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_some_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTestVtable {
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
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        //                    ^ function position
        // Encodes positions 24 and 63
        //                      ^ function position
        let code = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}//# functionsCalledOnLoad=wBuC\nfunction test_function_3(test_param3) {}\nlet test_function_4 = (test_param4) => {}".p();
        //                        ^ function position
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 860);
        expect_true!(
            self.function_is_compiled(c"test_function_1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_1\")",
            862
        );
        expect_true!(
            self.function_is_compiled(c"test_function_2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_2\")",
            863
        );
        expect_true!(
            self.function_is_compiled(c"test_function_3".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_3\")",
            864
        );
        expect_true_2!(
            self.function_is_compiled(c"test_function_4".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_4\")",
            865
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_continued_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsPerFunctionMagicCommentContinued".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 831)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 831), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 831), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest>(TestFactoryImpl::<CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_continued_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTestVtable {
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
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    pub base: CompileHintsTest,
}

rt::derives!(CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest, base: CompileHintsTest);

impl CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    pub unsafe fn test_body(&self) {
        let url = c"http://www.foo.com/foo.js".p();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, url)),
                13,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        let context = Context::make(
            TestWithIsolate::isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        let code = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}".p();
        //                        ^ function position
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, code),
                origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        let result = script.run(context);
        expect_false!(result.is_empty(), c"../../test/unittests/api/v8-script-unittest.cc", c"result.IsEmpty()", 892);
        expect_false!(
            self.function_is_compiled(c"test_function_1".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_1\")",
            894
        );
        expect_false_2!(
            self.function_is_compiled(c"test_function_2".p()),
            c"../../test/unittests/api/v8-script-unittest.cc",
            c"FunctionIsCompiled(\"test_function_2\")",
            895
        );
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_not_enabled_by_compile_options_test_test_info()
 {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CompileHintsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 869)).0), get_type_id_compile_hints_test(), SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 869), SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 869), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest>(TestFactoryImpl::<CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_not_enabled_by_compile_options_test())).0).release().cast())
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        CompileHintsTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompileHintsTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTestVtable {
    pub destroy: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest),
    pub delete: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest),
    pub set_up: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest),
    pub tear_down: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest),
    pub test_body: unsafe fn(*mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest),
    pub setup: unsafe fn(
        *mut CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE:
    rt::Const<(rt::VTable<CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTestVtable {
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
pub struct HistogramRecorder {
    pub _empty: u8,
}

impl HistogramRecorder {
    #[inline]
    pub unsafe fn reset() {
        let _guard = rt::scoped(MutexGuard::new(HISTOGRAM_RECORDER_MUTEX.p()));
        HISTOGRAM_RECORDER_HISTOGRAMS.p().clear();
    }

    #[inline]
    pub unsafe fn create_histogram(name: Ptr<i8>, min: i32, max: i32, buckets: usize) -> Ptr<rt::c_void> {
        let _guard = rt::scoped(MutexGuard::new(HISTOGRAM_RECORDER_MUTEX.p()));
        let entry = HISTOGRAM_RECORDER_HISTOGRAMS
            .p()
            .index_2(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
        if !entry.to_bool() {
            entry.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    make_unique::<_, UniquePtrI32VectorDefaultDelete>(vector::<i32, allocator<i32>>::new()),
                )
                .0,
            ));
        }
        entry.get().cast()
    }

    pub unsafe fn create_histogram_plain(p0: *const i8, p1: i32, p2: i32, p3: usize) -> *mut rt::c_void {
        Self::create_histogram(Ptr::new(p0), p1, p2, p3).raw()
    }

    #[inline]
    pub unsafe fn add_histogram_sample(histogram: Ptr<rt::c_void>, sample: i32) {
        let _guard = rt::scoped(MutexGuard::new(HISTOGRAM_RECORDER_MUTEX.p()));
        histogram.cast::<vector<i32, allocator<i32>>>().push_back_copy(sample);
    }

    pub unsafe fn add_histogram_sample_plain(p0: *mut rt::c_void, p1: i32) {
        Self::add_histogram_sample(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn count(name: Ptr<i8>) -> usize {
        let _guard = rt::scoped(MutexGuard::new(HISTOGRAM_RECORDER_MUTEX.p()));
        let it = HISTOGRAM_RECORDER_HISTOGRAMS.p().find_mut_less(name.p());
        if eq(it, HISTOGRAM_RECORDER_HISTOGRAMS.p().end_mut()) || !it.arrow().second.to_bool() {
            return 0;
        }
        it.arrow().second.arrow().size()
    }
}

pub static HISTOGRAM_RECORDER_MUTEX: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_histogram_recorder_mutex() {
    HISTOGRAM_RECORDER_MUTEX.p().construct();
    rt::at_exit!(HISTOGRAM_RECORDER_MUTEX.p());
}

pub static HISTOGRAM_RECORDER_HISTOGRAMS: rt::Global<MapI32VectorUniquePtr> = rt::Global::zeroed();

pub unsafe fn start_histogram_recorder_histograms() {
    HISTOGRAM_RECORDER_HISTOGRAMS.p().construct();
    rt::at_exit!(HISTOGRAM_RECORDER_HISTOGRAMS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeThread {
    pub base: Thread,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

rt::derives!(OffThreadDeserializeThread, base: Thread);

impl OffThreadDeserializeThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OFF_THREAD_DESERIALIZE_THREAD_VTABLE));
        self.task.destroy::<(), (), (), ()>();
        Thread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ConsumeCodeCacheTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"OffThreadDeserializeThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(OFF_THREAD_DESERIALIZE_THREAD_VTABLE));
        self.m().task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_ptr(task);
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }

    #[inline]
    pub unsafe fn take_task(&self) -> unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>> {
        unique_ptr::new_move(self.task.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeThreadVtable {
    pub destroy: unsafe fn(*mut OffThreadDeserializeThread),
    pub delete: unsafe fn(*mut OffThreadDeserializeThread),
    pub run: unsafe fn(*mut OffThreadDeserializeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut OffThreadDeserializeThread),
    pub dispatch: unsafe fn(*mut OffThreadDeserializeThread),
}

impl rt::Destroy for OffThreadDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut OffThreadDeserializeThread) { OffThreadDeserializeThread::destroy(&*this) }
}

pub static OFF_THREAD_DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<OffThreadDeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OffThreadDeserializeThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestCompileAndDeserializeHistogramsTest {
    pub base: ScriptTest,
}

rt::derives!(ScriptTestCompileAndDeserializeHistogramsTest, base: ScriptTest);

impl ScriptTestCompileAndDeserializeHistogramsTest {
    pub unsafe fn test_body(&self) {
        HistogramRecorder::reset();
        TestWithIsolate::isolate(self).set_create_histogram_function(Some(HistogramRecorder::create_histogram_plain));
        TestWithIsolate::isolate(self)
            .set_add_histogram_sample_function(Some(HistogramRecorder::add_histogram_sample_plain));
        rt::local!(
            classic_origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"classic.js".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                false,
                Local::new()
            )
        );
        rt::local!(
            module_origin = ScriptOrigin::construct(
                Local::from_local(TestWithIsolate::new_string(self, c"module.mjs".p())),
                0,
                0,
                false,
                -1,
                Local::new(),
                false,
                false,
                true,
                Local::new()
            )
        );
        // 1. Main-thread classic script compile.
        let classic_code = c"function classic_fn() { return 1; }".p();
        rt::scoped!(
            ScriptCompilerSource,
            classic_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, classic_code),
                classic_origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let classic_script = Ptr::to(&mut ScriptCompiler::compile(
            self.v8_context(),
            classic_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, classic_cache = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(ScriptCompiler::create_code_cache(classic_script.get_unbound_script())));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            975
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            977
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            979
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            981
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            983
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Module".p())),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            985
        );
        // 2. Main-thread module script compile.
        let module_code = c"export function module_fn() { return 2; }".p();
        rt::scoped!(
            ScriptCompilerSource,
            module_source = ScriptCompilerSource::with_origin(
                TestWithIsolate::new_string(self, module_code),
                module_origin,
                Ptr::null(),
                Ptr::null()
            )
        );
        let module = Ptr::to(&mut ScriptCompiler::compile_module(
            TestWithIsolate::isolate(self),
            module_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked();
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, module_cache = unique_ptr::<CachedData, default_delete<CachedData>>::with_ptr(ScriptCompiler::create_code_cache_unbound_module_script(module.get_unbound_module_script())));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            997
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            999
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1001
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1003
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1005
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1007
        );
        // 3. Main-thread classic script deserialize.
        TestWithIsolate::i_isolate(self).compilation_cache().clear();
        {
            let cached_data = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
            cached_data.construct(classic_cache.data, classic_cache.length, BufferPolicy::BufferNotOwned);
            rt::scoped!(
                ScriptCompilerSource,
                cached_classic_source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, classic_code),
                    classic_origin,
                    cached_data,
                    Ptr::null()
                )
            );
            Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                cached_classic_source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            expect_false_2!(
                cached_classic_source.get_cached_data().rejected,
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"cached_classic_source.GetCachedData()->rejected",
                1020
            );
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1023
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1025
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".p())),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1027
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1029
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1031
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".p())),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1033
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"3u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1034
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1036
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1038
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1040
        );
        // 4. Main-thread module script deserialize.
        TestWithIsolate::i_isolate(self).compilation_cache().clear();
        {
            let cached_data = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
            cached_data.construct(module_cache.data, module_cache.length, BufferPolicy::BufferNotOwned);
            rt::scoped!(
                ScriptCompilerSource,
                cached_module_source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, module_code),
                    module_origin,
                    cached_data,
                    Ptr::null()
                )
            );
            Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                cached_module_source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            expect_false_2!(
                cached_module_source.get_cached_data().rejected,
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"cached_module_source.GetCachedData()->rejected",
                1053
            );
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1056
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1058
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1060
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1062
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1064
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1066
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"4u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1067
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1069
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1071
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1073
        );
        // 5. Background streaming classic script compile.
        {
            let mut chunks: [Ptr<i8>; 2] = [c"function streamed_classic() { return 3; }".p(), Ptr::null()];
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(
                            make_unique::<_, unique_ptr<TestSourceStream, default_delete<TestSourceStream>>>(
                                TestSourceStream::new(chunks.p().cast())
                            )
                        )
                        .0
                    )),
                    StreamedSourceEncoding::ONE_BYTE
                )
            );
            rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(TestWithIsolate::isolate(self), streamed_source, ScriptType::Classic, ScriptCompiler::NO_COMPILE_OPTIONS, None, Ptr::null())));
            StreamerThread::start_thread_for_task_and_join(task.get());
            task.reset_ptr(Ptr::null());
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                full_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                    TestSourceStream::full_source_string(chunks.p().cast())
                )
            );
            Ptr::to(&mut ScriptCompiler::compile_streamed_source(
                self.v8_context(),
                streamed_source,
                TestWithIsolate::new_string(self, full_source.get()),
                classic_origin,
            ))
            .to_local_checked();
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1096
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1098
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".p())),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1100
        );
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"5u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1101
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"3u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1103
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1105
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1107
        );
        // 6. Background streaming module script compile.
        {
            let mut chunks: [Ptr<i8>; 2] = [c"export function streamed_module() { return 4; }".p(), Ptr::null()];
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    unique_ptr::<ExternalSourceStream, default_delete<ExternalSourceStream>>::from_unique_ptr(Ptr::to(
                        &mut rt::scoped(
                            make_unique::<_, unique_ptr<TestSourceStream, default_delete<TestSourceStream>>>(
                                TestSourceStream::new(chunks.p().cast())
                            )
                        )
                        .0
                    )),
                    StreamedSourceEncoding::ONE_BYTE
                )
            );
            rt::scoped!(unique_ptr<ScriptStreamingTask, default_delete<ScriptStreamingTask>>, task = unique_ptr::<ScriptStreamingTask, default_delete<ScriptStreamingTask>>::with_ptr(ScriptCompiler::start_streaming(TestWithIsolate::isolate(self), streamed_source, ScriptType::Module, ScriptCompiler::NO_COMPILE_OPTIONS, None, Ptr::null())));
            StreamerThread::start_thread_for_task_and_join(task.get());
            task.reset_ptr(Ptr::null());
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                full_source = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                    TestSourceStream::full_source_string(chunks.p().cast())
                )
            );
            Ptr::to(&mut ScriptCompiler::compile_module_context(
                self.v8_context(),
                streamed_source,
                TestWithIsolate::new_string(self, full_source.get()),
                module_origin,
            ))
            .to_local_checked();
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1131
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1133
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1135
        );
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".p())),
            u32,
            usize,
            c"6u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1136
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".p())),
            u32,
            usize,
            c"3u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1138
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".p())),
            u32,
            usize,
            c"3u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1140
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1142
        );
        // 7. Background classic script deserialize.
        TestWithIsolate::i_isolate(self).compilation_cache().clear();
        {
            rt::object!(
                deserialize_thread = OffThreadDeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    TestWithIsolate::isolate(self),
                    make_unique_cached_data(classic_cache.data, classic_cache.length, BufferPolicy::BufferNotOwned)
                ))
            );
            check!(deserialize_thread.start(), c"deserialize_thread.Start()");
            deserialize_thread.join();
            let cached_data = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
            cached_data.construct(classic_cache.data, classic_cache.length, BufferPolicy::BufferNotOwned);
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, classic_code),
                    classic_origin,
                    cached_data,
                    Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0).release()
                )
            );
            Ptr::to(&mut ScriptCompiler::compile(
                self.v8_context(),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            expect_false_2!(
                source.get_cached_data().rejected,
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"source.GetCachedData()->rejected",
                1164
            );
        }
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1169
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(
                c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".p()
            )),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1172
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut HistogramRecorder::count(
                c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".p()
            )),
            u32,
            usize,
            c"0u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1176
        );
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".p())),
            u32,
            usize,
            c"3u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1177
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1179
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".p())),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1181
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1183
        );
        // 8. Background module script deserialize.
        TestWithIsolate::i_isolate(self).compilation_cache().clear();
        {
            rt::object!(
                deserialize_thread = OffThreadDeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    TestWithIsolate::isolate(self),
                    make_unique_cached_data(module_cache.data, module_cache.length, BufferPolicy::BufferNotOwned)
                ))
            );
            check!(deserialize_thread.start(), c"deserialize_thread.Start()");
            deserialize_thread.join();
            let cached_data = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
            cached_data.construct(module_cache.data, module_cache.length, BufferPolicy::BufferNotOwned);
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    TestWithIsolate::new_string(self, module_code),
                    module_origin,
                    cached_data,
                    Ptr::to(&mut rt::scoped(deserialize_thread.take_task()).0).release()
                )
            );
            Ptr::to(&mut ScriptCompiler::compile_module(
                TestWithIsolate::isolate(self),
                source.p(),
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ))
            .to_local_checked();
            expect_false_2!(
                source.get_cached_data().rejected,
                c"../../test/unittests/api/v8-script-unittest.cc",
                c"source.GetCachedData()->rejected",
                1205
            );
        }
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1210
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(
                c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".p()
            )),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1213
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut HistogramRecorder::count(
                c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".p()
            )),
            u32,
            usize,
            c"1u",
            c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1217
        );
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".p())),
            u32,
            usize,
            c"4u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1218
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1220
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1222
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".p())),
            u32,
            usize,
            c"2u",
            c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")",
            c"../../test/unittests/api/v8-script-unittest.cc",
            1224
        );
        TestWithIsolate::isolate(self).set_create_histogram_function(None);
        TestWithIsolate::isolate(self).set_add_histogram_sample_function(None);
        HistogramRecorder::reset();
    }
}

pub static SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_script_test_compile_and_deserialize_histograms_test_test_info() {
    *SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ScriptTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompileAndDeserializeHistograms".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/v8-script-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_type_id_script_test(), SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 955), SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/v8-script-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrScriptTestCompileAndDeserializeHistogramsTest>(TestFactoryImpl::<ScriptTestCompileAndDeserializeHistogramsTest>::new_script_test_compile_and_deserialize_histograms_test())).0).release().cast())
    };
}

impl ScriptTestCompileAndDeserializeHistogramsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ScriptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ScriptTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestCompileAndDeserializeHistogramsTestVtable {
    pub destroy: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest),
    pub delete: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest),
    pub set_up: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest),
    pub tear_down: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest),
    pub test_body: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest),
    pub setup: unsafe fn(*mut ScriptTestCompileAndDeserializeHistogramsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<ScriptTestCompileAndDeserializeHistogramsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ScriptTestCompileAndDeserializeHistogramsTestVtable {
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
