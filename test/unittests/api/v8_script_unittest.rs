// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-script-unittest.cc

use crate::builtin_definitions::builtin;
use crate::imports::{strcmp, strncmp};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_isolate::{Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_promise::{Promise, PromiseState};
use crate::include::v8_script::{
    BufferPolicy, CachedData, CompileHintsCollector, ConsumeCodeCacheTask, Module, NoCacheReason, Script,
    ScriptCompiler, ScriptCompilerSource, ScriptStreamingTask, ScriptType, StreamedSource, StreamedSourceEncoding,
    UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_ptr___wrap_iter_6;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::map::{MapI32VectorUniquePtr, __map_iterator, eq};
use crate::lib::memory::{
    UniquePtrCachedData, UniquePtrCompileHintsTestCompileHintsMagicCommentAfterCommentsTest,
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
    UniquePtrCompileHintsTestStreamingCompileHintsTest, UniquePtrConsumeCodeCacheTask, UniquePtrExternalSourceStream,
    UniquePtrI32Vector, UniquePtrI8Array, UniquePtrScriptStreamingTask,
    UniquePtrScriptTestCompileAndDeserializeHistogramsTest, UniquePtrScriptTestCompileHintsMagicCommentInvalid2Test,
    UniquePtrScriptTestGetEmptyStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetMixedStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetMultipleStalledTopLevelAwaitMessageTest,
    UniquePtrScriptTestGetSingleStalledTopLevelAwaitMessageTest, UniquePtrScriptTestGetSourceMappingUrlFromCommentTest,
    UniquePtrScriptTestIgnoreOriginSourceMapEmptyStringTest,
    UniquePtrScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest,
    UniquePtrScriptTestProduceCompileHintsForArrowFunctionsTest, UniquePtrScriptTestProduceCompileHintsTest,
    UniquePtrScriptTestUnboundScriptPositionTest, UniquePtrTestSourceStream, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, add_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorI32VectorUniquePtr, __tree_node};
use crate::lib::utility::{PairModuleLocalVector, PairStringBasicStringConstI32VectorUniquePtr};
use crate::lib::vector::{VectorI32Allocator, VectorStringAllocator};
use crate::opaque::ValueTypeI32VectorUniquePtr;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_eq_3, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::copies::base::logging::cmp_eq_impl_promise_state;
use crate::src::execution::isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::lib::memory::make_unique_0_cached_data;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_compile_hints_test, get_type_id_script_test,
};
use crate::test_::unittests::test_utils::{
    StreamerThread, WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

pub unsafe fn value_equals_string(isolate: *mut Isolate, lhs: Local<Value>, rhs: *const i8) -> bool {
    check!(!lhs.base.base.is_empty(), c"!lhs.IsEmpty()");
    check!(Value::is_string(Local::<Value>::arrow(&raw const lhs)), c"lhs->IsString()");
    rt::object!(utf8_lhs = Utf8Value::construct(isolate, lhs));
    strcmp(rhs, Utf8Value::deref(utf8_lhs)) == 0
}

pub unsafe fn from_v8_string(ret: *mut basic_string<i8>, isolate: *mut Isolate, str_: Local<String>) {
    rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(str_)));
    <basic_string<i8>>::construct_with_s(ret, Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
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
            Local::<Value>::from_local(specifier),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new()
        )
    );
    rt::object!(specifier_string = Utf8Value::construct(isolate, Local::<Value>::from_local(specifier)));
    rt::object!(basic_string<i8>, source_string = <basic_string<i8>>::construct_with_s(c"const promise = new Promise((resolve, reject) => {\n  if (should_resolve) {\n    resolve();\n  }\n});\nawait promise;\n".as_ptr(), rt::zeroed!(allocator<i8>)));
    if strncmp(Utf8Value::deref(specifier_string), c"stall".as_ptr(), 5) == 0 {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"const should_resolve = false;\n".as_ptr(), source_string);
            <basic_string<i8>>::assign_move(source_string, t.live());
        }
    } else if strncmp(Utf8Value::deref(specifier_string), c"resolve".as_ptr(), 7) == 0 {
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"const should_resolve = true;\n".as_ptr(), source_string);
            <basic_string<i8>>::assign_move(source_string, t.live());
        }
    } else {
        unreachable!();
    }
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                <basic_string<i8>>::c_str(source_string),
                NewStringType::Normal,
                -1
            )),
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    let res = ScriptCompiler::compile_module(
        isolate,
        &raw mut source,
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
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl ScriptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const SCRIPT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn test_get_stalled_top_level_await_message(
        this: *mut Self,
        source_str: *const i8,
        expected_stalled: *mut VectorStringAllocator,
    ) {
        let _iscope = rt::scoped(IsolateScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(cscope = ContextScope::construct(context));
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"root.mjs".as_ptr()
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source_str), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let root = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            Module::instantiate_module_2(
                Local::<Module>::arrow(&raw const root),
                context,
                Some(resolve_to_top_level_await_plain),
                None
            )
            .from_maybe(&false),
            c"root->InstantiateModule(context, ResolveToTopLevelAwait) .FromMaybe(false)"
        );
        let promise = MaybeLocal::<Promise>::to_local_checked(&mut Module::evaluate(
            Local::<Module>::arrow(&raw const root),
            context,
        ))
        .as__2();
        Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let _cmp = cmp_eq_impl_promise_state(
            if VectorStringAllocator::size(expected_stalled) > 0 {
                PromiseState::Pending
            } else {
                PromiseState::Fulfilled
            },
            Promise::state(Local::<Promise>::arrow(&raw const promise)),
        );
        rt::check!(_cmp, v8_fatal, c"expected_stalled.size() > 0 ? v8::Promise::PromiseState::kPending : v8::Promise::PromiseState::kFulfilled == promise->State()");
        rt::object!(PairModuleLocalVector, parts = Module::get_stalled_top_level_await_messages(Local::<Module>::arrow(&raw const root), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)));
        let stalled_modules = &raw mut (*parts).first;
        let stalled_messages = &raw mut (*parts).second;
        check_eq_3!(
            VectorStringAllocator::size(expected_stalled),
            LocalVector::<Module>::size(stalled_modules),
            c"expected_stalled.size() == stalled_modules.size()"
        );
        check_eq_3!(
            VectorStringAllocator::size(expected_stalled),
            LocalVector::<Message>::size(stalled_messages),
            c"expected_stalled.size() == stalled_messages.size()"
        );
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(expected_stalled) {
            let message = *LocalVector::<Message>::index(stalled_messages, i);
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                cmp_eq_impl_str(c"Top-level await promise never resolved".as_ptr(), {
                    from_v8_string(t.p(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Message::get(Local::<Message>::arrow(&raw const message)));
                    t.live()
                })
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"Top-level await promise never resolved\" == from_v8_string(isolate(), message->Get())"
            );
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                cmp_eq_impl_string_2(VectorStringAllocator::index(expected_stalled, i), {
                    from_v8_string(t.p(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Message::get_script_resource_name(Local::<Message>::arrow(&raw const message)).as_string());
                    t.live()
                })
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"expected_stalled[i] == from_v8_string(isolate(), message->GetScriptResourceName().As<String>())"
            );
            let _cmp: bool = {
                let mut t = rt::room!(MaybeLocal<String>);
                rt::temp!(t_2, basic_string<i8>);
                cmp_eq_impl_str(c"await promise;".as_ptr(), {
                    from_v8_string(t_2.p(), WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), MaybeLocal::<String>::to_local_checked({
                        t = Message::get_source_line(Local::<Message>::arrow(&raw const message), context);
                        &raw mut t
                    }));
                    t_2.live()
                })
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"\"await promise;\" == from_v8_string(isolate(), message->GetSourceLine(context).ToLocalChecked())"
            );
            check_eq!(
                7,
                Maybe::<i32>::to_checked(&Message::get_line_number(
                    Local::<Message>::arrow(&raw const message),
                    context
                )),
                c"7 == message->GetLineNumber(context).ToChecked()"
            );
            check_eq!(
                0,
                Maybe::<i32>::to_checked(&Message::get_start_column_with_context(
                    Local::<Message>::arrow(&raw const message),
                    context
                )),
                c"0 == message->GetStartColumn(context).ToChecked()"
            );
            check_eq!(
                1,
                Maybe::<i32>::to_checked(&Message::get_end_column_with_context(
                    Local::<Message>::arrow(&raw const message),
                    context
                )),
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
    type_info: std::ptr::null(),
    slots: ScriptTestVtable {
        destroy: ScriptTest::destroy,
        delete: |p0| unsafe {
            ScriptTest::destroy(p0);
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
pub struct CompileHintsTest {
    pub base: ScriptTest,
}

impl CompileHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) = &raw const COMPILE_HINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }

    #[inline]
    pub unsafe fn produce_compile_hints_helper(
        ret: *mut VectorI32Allocator,
        this: *mut Self,
        sources: initializer_list<*const i8>,
    ) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let mut top_level_script = Local::<Script>::new();
        let mut first = true;
        for source in rt::values(sources.begin(), sources.end()) {
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::PRODUCE_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ));
            if first {
                top_level_script = script;
                first = false;
            }
            let result = Script::run(
                Local::<Script>::arrow(&raw const script),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        CompileHintsCollector::get_compile_hints(
            ret,
            Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(Local::<Script>::arrow(
                &raw const top_level_script,
            ))),
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
    }

    #[inline]
    pub unsafe fn function_is_compiled(this: *mut Self, name: *const i8) -> bool {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, name), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let mut result = Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let function = cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Utils::open_handle_data(
            Local::<Value>::deref(&MaybeLocal::<Value>::to_local_checked(&raw mut result)) as *const Data,
        ));
        let builtin = Code::builtin_id(
            JSFunction::code(
                function.arrow().arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            )
            .arrow(),
        );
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestVtable {
        destroy: CompileHintsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTest::destroy(p0);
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
pub struct ScriptTestUnboundScriptPositionTest {
    pub base: ScriptTest,
}

impl ScriptTestUnboundScriptPositionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var foo;".as_ptr()), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ =
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(value_equals_string(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            UnboundScript::get_script_name(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                                Local::<Script>::arrow(&raw const script)
                            ))),
                            url
                        )),
                        expected_result: true
                    }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        176,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValueEqualsString( isolate(), script->GetUnboundScript()->GetScriptName(), url)"
                                    .as_ptr(),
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
        let unbound_script = Script::get_unbound_script(Local::<Script>::arrow(&raw const script));
        let line_number = UnboundScript::get_line_number(Local::<UnboundScript>::arrow(&raw const unbound_script), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"line_number".as_ptr(),
                &13,
                &raw const line_number,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let column_number =
            UnboundScript::get_column_number(Local::<UnboundScript>::arrow(&raw const unbound_script), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"column_number".as_ptr(),
                &0,
                &raw const column_number,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestUnboundScriptPositionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UnboundScriptPosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrScriptTestUnboundScriptPositionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestUnboundScriptPositionTest>>(TestFactoryImplVtable::<ScriptTestUnboundScriptPositionTest>::new_script_test_unbound_script_position_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestUnboundScriptPositionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_UNBOUND_SCRIPT_POSITION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestUnboundScriptPositionTestVtable {
        destroy: ScriptTestUnboundScriptPositionTest::destroy,
        delete: |p0| unsafe {
            ScriptTestUnboundScriptPositionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestUnboundScriptPositionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetSourceMappingUrlFromCommentTest {
    pub base: ScriptTest,
}

impl ScriptTestGetSourceMappingUrlFromCommentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr()), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Local<UnboundScript>);
                rt::temp!(t_2, basic_string<i8>);
                EqHelper::compare::<[i8; 11], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"foo.js.map\"".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    rt::literal(b"foo.js.map\0"),
                    {
                        from_v8_string(
                            t_2.p(),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            UnboundScript::get_source_mapping_url(Local::<UnboundScript>::arrow({
                                t = Script::get_unbound_script(Local::<Script>::arrow(&raw const script));
                                &raw const t
                            }))
                            .as_string(),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_script_test_get_source_mapping_url_from_comment_test_test_info() {
    *SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestGetSourceMappingUrlFromCommentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetSourceMappingUrlFromComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    185,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                185,
            ),
            UniquePtrScriptTestGetSourceMappingUrlFromCommentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestGetSourceMappingUrlFromCommentTest>>(TestFactoryImplVtable::<ScriptTestGetSourceMappingUrlFromCommentTest>::new_script_test_get_source_mapping_url_from_comment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestGetSourceMappingUrlFromCommentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_GET_SOURCE_MAPPING_URL_FROM_COMMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestGetSourceMappingUrlFromCommentTestVtable {
        destroy: ScriptTestGetSourceMappingUrlFromCommentTest::destroy,
        delete: |p0| unsafe {
            ScriptTestGetSourceMappingUrlFromCommentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestGetSourceMappingUrlFromCommentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    pub base: ScriptTest,
}

impl ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        let api_source_map: *const i8 = c"http://override/foo.js.map".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    api_source_map
                )),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr()), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Local<UnboundScript>);
                rt::temp!(t_2, basic_string<i8>);
                EqHelper::compare::<*const i8, basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"api_source_map".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    &raw const api_source_map,
                    {
                        from_v8_string(
                            t_2.p(),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            UnboundScript::get_source_mapping_url(Local::<UnboundScript>::arrow({
                                t = Script::get_unbound_script(Local::<Script>::arrow(&raw const script));
                                &raw const t
                            }))
                            .as_string(),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_origin_source_map_overrides_source_mapping_url_comment_test_test_info() {
    *SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OriginSourceMapOverridesSourceMappingUrlComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                201,
            ),
            UniquePtrScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest>>(TestFactoryImplVtable::<ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest>::new_script_test_origin_source_map_overrides_source_mapping_url_comment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_ORIGIN_SOURCE_MAP_OVERRIDES_SOURCE_MAPPING_URL_COMMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTestVtable {
        destroy: ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest::destroy,
        delete: |p0| unsafe {
            ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestOriginSourceMapOverridesSourceMappingUrlCommentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    pub base: ScriptTest,
}

impl ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        let api_source_map: *const i8 = rt::EMPTY.as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    api_source_map
                )),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr()), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Local<UnboundScript>);
                rt::temp!(t_2, basic_string<i8>);
                EqHelper::compare::<[i8; 11], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"foo.js.map\"".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    rt::literal(b"foo.js.map\0"),
                    {
                        from_v8_string(
                            t_2.p(),
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            UnboundScript::get_source_mapping_url(Local::<UnboundScript>::arrow({
                                t = Script::get_unbound_script(Local::<Script>::arrow(&raw const script));
                                &raw const t
                            }))
                            .as_string(),
                        );
                        t_2.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_ignore_origin_source_map_empty_string_test_test_info() {
    *SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestIgnoreOriginSourceMapEmptyStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IgnoreOriginSourceMapEmptyString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    219,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                219,
            ),
            UniquePtrScriptTestIgnoreOriginSourceMapEmptyStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestIgnoreOriginSourceMapEmptyStringTest>>(TestFactoryImplVtable::<ScriptTestIgnoreOriginSourceMapEmptyStringTest>::new_script_test_ignore_origin_source_map_empty_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestIgnoreOriginSourceMapEmptyStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_IGNORE_ORIGIN_SOURCE_MAP_EMPTY_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestIgnoreOriginSourceMapEmptyStringTestVtable {
        destroy: ScriptTestIgnoreOriginSourceMapEmptyStringTest::destroy,
        delete: |p0| unsafe {
            ScriptTestIgnoreOriginSourceMapEmptyStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestIgnoreOriginSourceMapEmptyStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

impl ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            ScriptTest::test_get_stalled_top_level_await_message(
                this as *mut ScriptTest,
                c"import 'stall.mjs';".as_ptr(),
                {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                <basic_string<i8>>::construct_with_s(
                                    t.p() as *mut basic_string<i8>,
                                    c"stall.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
    }
}

pub static SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_single_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestGetSingleStalledTopLevelAwaitMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetSingleStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrScriptTestGetSingleStalledTopLevelAwaitMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestGetSingleStalledTopLevelAwaitMessageTest>>(TestFactoryImplVtable::<ScriptTestGetSingleStalledTopLevelAwaitMessageTest>::new_script_test_get_single_stalled_top_level_await_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestGetSingleStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_GET_SINGLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestGetSingleStalledTopLevelAwaitMessageTestVtable {
        destroy: ScriptTestGetSingleStalledTopLevelAwaitMessageTest::destroy,
        delete: |p0| unsafe {
            ScriptTestGetSingleStalledTopLevelAwaitMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestGetSingleStalledTopLevelAwaitMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

impl ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, [basic_string<i8>; 4]);
            rt::temp!(t_2, VectorStringAllocator);
            ScriptTest::test_get_stalled_top_level_await_message(
                this as *mut ScriptTest,
                c"import 'stall.mjs';\nimport 'stall_2.mjs';\nimport 'stall_3.mjs';\nimport 'stall_4.mjs';\n".as_ptr(),
                {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"stall.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"stall_2.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"stall_3.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    c"stall_4.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
    }
}

pub static SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_multiple_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestGetMultipleStalledTopLevelAwaitMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetMultipleStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    241,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                241,
            ),
            UniquePtrScriptTestGetMultipleStalledTopLevelAwaitMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestGetMultipleStalledTopLevelAwaitMessageTest>>(TestFactoryImplVtable::<ScriptTestGetMultipleStalledTopLevelAwaitMessageTest>::new_script_test_get_multiple_stalled_top_level_await_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestGetMultipleStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_GET_MULTIPLE_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestGetMultipleStalledTopLevelAwaitMessageTestVtable {
        destroy: ScriptTestGetMultipleStalledTopLevelAwaitMessageTest::destroy,
        delete: |p0| unsafe {
            ScriptTestGetMultipleStalledTopLevelAwaitMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestGetMultipleStalledTopLevelAwaitMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

impl ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            ScriptTest::test_get_stalled_top_level_await_message(
                this as *mut ScriptTest,
                c"import 'stall.mjs';\nimport 'resolve.mjs';\nimport 'stall_2.mjs';\nimport 'resolve.mjs';\n".as_ptr(),
                {
                    VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    c"stall.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"stall_2.mjs".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
    }
}

pub static SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_mixed_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestGetMixedStalledTopLevelAwaitMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetMixedStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    250,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                250,
            ),
            UniquePtrScriptTestGetMixedStalledTopLevelAwaitMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestGetMixedStalledTopLevelAwaitMessageTest>>(TestFactoryImplVtable::<ScriptTestGetMixedStalledTopLevelAwaitMessageTest>::new_script_test_get_mixed_stalled_top_level_await_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestGetMixedStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_GET_MIXED_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestGetMixedStalledTopLevelAwaitMessageTestVtable {
        destroy: ScriptTestGetMixedStalledTopLevelAwaitMessageTest::destroy,
        delete: |p0| unsafe {
            ScriptTestGetMixedStalledTopLevelAwaitMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestGetMixedStalledTopLevelAwaitMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    pub base: ScriptTest,
}

impl ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    pub unsafe fn test_body(this: *mut Self) {
        ScriptTest::test_get_stalled_top_level_await_message(
            this as *mut ScriptTest,
            c"import 'resolve.mjs';\nimport 'resolve_2.mjs';\nimport 'resolve_3.mjs';\n".as_ptr(),
            &mut rt::scoped(VectorStringAllocator::new()).0,
        );
    }
}

pub static SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_get_empty_stalled_top_level_await_message_test_test_info() {
    *SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestGetEmptyStalledTopLevelAwaitMessageTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetEmptyStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    259,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                259,
            ),
            UniquePtrScriptTestGetEmptyStalledTopLevelAwaitMessageTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestGetEmptyStalledTopLevelAwaitMessageTest>>(TestFactoryImplVtable::<ScriptTestGetEmptyStalledTopLevelAwaitMessageTest>::new_script_test_get_empty_stalled_top_level_await_message_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestGetEmptyStalledTopLevelAwaitMessageTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_GET_EMPTY_STALLED_TOP_LEVEL_AWAIT_MESSAGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestGetEmptyStalledTopLevelAwaitMessageTestVtable {
        destroy: ScriptTestGetEmptyStalledTopLevelAwaitMessageTest::destroy,
        delete: |p0| unsafe {
            ScriptTestGetEmptyStalledTopLevelAwaitMessageTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestGetEmptyStalledTopLevelAwaitMessageTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestProduceCompileHintsTest {
    pub base: ScriptTest,
}

impl ScriptTestProduceCompileHintsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let code: *const i8 = c"function lazy1() {} function lazy2() {} lazy1();".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        // Test producing compile hints.
        {
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::PRODUCE_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                284,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            289,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &1,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                293,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        VectorI32Allocator::index(compile_hints, 0),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                294,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // The previous data is still there if we retrieve compile hints again.
            {
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                expect_eq!(
                    &1,
                    &VectorI32Allocator::size(compile_hints),
                    c"compile_hints.size()",
                    c"../../test/unittests/api/v8-script-unittest.cc"
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        VectorI32Allocator::index(compile_hints, 0),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                302,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // Call the other lazy function and retrieve compile hints again.
            let code2: *const i8 = c"lazy2();".as_ptr();
            rt::scoped!(ScriptCompilerSource, script_source2 = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code2), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let script2 = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source2,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result2 = Script::run(Local::<Script>::arrow(&raw const script2), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result2.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            313,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result2.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &2,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                317,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        VectorI32Allocator::index(compile_hints, 0),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                318,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"34".as_ptr(),
                        c"compile_hints[1]".as_ptr(),
                        &34,
                        VectorI32Allocator::index(compile_hints, 1),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                319,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
        // Test that compile hints are not produced unless the relevant compile option
        // is set.
        {
            let nohints_code: *const i8 =
                c"function nohints_lazy1() {} function nohints_lazy2() {} nohints_lazy1();".as_ptr();
            rt::scoped!(ScriptCompilerSource, nohints_script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, nohints_code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut nohints_script_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                338,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            343,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                347,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_script_test_produce_compile_hints_test_test_info() {
    *SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestProduceCompileHintsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProduceCompileHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrScriptTestProduceCompileHintsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestProduceCompileHintsTest>>(TestFactoryImplVtable::<ScriptTestProduceCompileHintsTest>::new_script_test_produce_compile_hints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestProduceCompileHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_PRODUCE_COMPILE_HINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestProduceCompileHintsTestVtable {
        destroy: ScriptTestProduceCompileHintsTest::destroy,
        delete: |p0| unsafe {
            ScriptTestProduceCompileHintsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestProduceCompileHintsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestProduceCompileHintsForArrowFunctionsTest {
    pub base: ScriptTest,
}

impl ScriptTestProduceCompileHintsForArrowFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let code: *const i8 = c"lazy1 = () => {}; (() => { lazy2 = () => {} })()".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        // Test producing compile hints.
        {
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::PRODUCE_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                369,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            374,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                378,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // Call one of the lazy functions and retrieve compile hints again.
            let code2: *const i8 = c"lazy1();".as_ptr();
            rt::scoped!(ScriptCompilerSource, script_source2 = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code2), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let script2 = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source2,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result2 = Script::run(Local::<Script>::arrow(&raw const script2), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result2.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            389,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result2.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &1,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                393,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"8".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &8,
                        VectorI32Allocator::index(compile_hints, 0),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                394,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // Call the other lazy function and retrieve the compile hints again.
            let code3: *const i8 = c"lazy2();".as_ptr();
            rt::scoped!(ScriptCompilerSource, script_source3 = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code3), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            let script3 = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source3,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result3 = Script::run(Local::<Script>::arrow(&raw const script3), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result3.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            405,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result3.IsEmpty()".as_ptr(),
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
                rt::object!(
                    VectorI32Allocator,
                    compile_hints = CompileHintsCollector::get_compile_hints(
                        Local::<CompileHintsCollector>::arrow(&Script::get_compile_hints_collector(
                            Local::<Script>::arrow(&raw const script)
                        )),
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters
                        )
                    )
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u32, usize>(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &2,
                        &VectorI32Allocator::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                409,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"8".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &8,
                        VectorI32Allocator::index(compile_hints, 0),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                410,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"35".as_ptr(),
                        c"compile_hints[1]".as_ptr(),
                        &35,
                        VectorI32Allocator::index(compile_hints, 1),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, gtest_message::Message);
                            rt::temp!(t_2, AssertHelper);
                            gtest_message::Message::construct(t.p());
                            let a = t.live() as *const gtest_message::Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                411,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_produce_compile_hints_for_arrow_functions_test_test_info() {
    *SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestProduceCompileHintsForArrowFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ProduceCompileHintsForArrowFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    352,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                352,
            ),
            UniquePtrScriptTestProduceCompileHintsForArrowFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestProduceCompileHintsForArrowFunctionsTest>>(TestFactoryImplVtable::<ScriptTestProduceCompileHintsForArrowFunctionsTest>::new_script_test_produce_compile_hints_for_arrow_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestProduceCompileHintsForArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_PRODUCE_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestProduceCompileHintsForArrowFunctionsTestVtable {
        destroy: ScriptTestProduceCompileHintsForArrowFunctionsTest::destroy,
        delete: |p0| unsafe {
            ScriptTestProduceCompileHintsForArrowFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestProduceCompileHintsForArrowFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn compile_hints_callback(position: i32, data: *mut rt::c_void) -> bool {
    let hints = data as *mut VectorI32Allocator;
    !eq_wrap_iter::<i32>(
        find_ptr___wrap_iter_6::<i32>(VectorI32Allocator::begin(hints), VectorI32Allocator::end(hints), position),
        VectorI32Allocator::end(hints),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestConsumeCompileHintsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestConsumeCompileHintsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        let mut compile_hints = rt::room!(VectorI32Allocator);
        CompileHintsTest::produce_compile_hints_helper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin: &[c"function lazy1() {} function lazy2() {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        {
            let code: *const i8 = c"function func1() {} function func2() {}".as_ptr();
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin_and_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, Some(compile_hints_callback), &raw mut compile_hints as *mut rt::c_void));
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::CONSUME_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            447,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        451,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_consume_compile_hints_test_test_info() {
    *COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestConsumeCompileHintsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConsumeCompileHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    423,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                423,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                423,
            ),
            UniquePtrCompileHintsTestConsumeCompileHintsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestConsumeCompileHintsTest>>(TestFactoryImplVtable::<CompileHintsTestConsumeCompileHintsTest>::new_compile_hints_test_consume_compile_hints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestConsumeCompileHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestConsumeCompileHintsTestVtable {
        destroy: CompileHintsTestConsumeCompileHintsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestConsumeCompileHintsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestConsumeCompileHintsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        let mut compile_hints = rt::room!(VectorI32Allocator);
        CompileHintsTest::produce_compile_hints_helper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin: &[c"lazy1 = (a, b, c) => {}; lazy2 = () => {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        {
            let code: *const i8 = c"func1 = (a, b, c) => {}; func2 = () => {}".as_ptr();
            rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin_and_callback(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, Some(compile_hints_callback), &raw mut compile_hints as *mut rt::c_void));
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut script_source,
                ScriptCompiler::CONSUME_COMPILE_HINTS,
                NoCacheReason::NoCacheNoReason,
            ));
            let result = Script::run(Local::<Script>::arrow(&raw const script), context);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(result.is_empty()),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            478,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_consume_compile_hints_for_arrow_functions_test_test_info() {
    *COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestConsumeCompileHintsForArrowFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConsumeCompileHintsForArrowFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrCompileHintsTestConsumeCompileHintsForArrowFunctionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestConsumeCompileHintsForArrowFunctionsTest>>(TestFactoryImplVtable::<CompileHintsTestConsumeCompileHintsForArrowFunctionsTest>::new_compile_hints_test_consume_compile_hints_for_arrow_functions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestConsumeCompileHintsForArrowFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_CONSUME_COMPILE_HINTS_FOR_ARROW_FUNCTIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestConsumeCompileHintsForArrowFunctionsTestVtable {
        destroy: CompileHintsTestConsumeCompileHintsForArrowFunctionsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestConsumeCompileHintsForArrowFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestConsumeCompileHintsForArrowFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestStreamingCompileHintsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestStreamingCompileHintsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        let mut compile_hints = rt::room!(VectorI32Allocator);
        CompileHintsTest::produce_compile_hints_helper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin: &[c"function lazy1() {} function lazy2() {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        // Consume compile hints.
        let mut chunks: [*const i8; 2] = [c"function func1() {} function func2() {}".as_ptr(), std::ptr::null::<i8>()];
        rt::object!(
            source = StreamedSource::construct_external_source_stream(
                UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrTestSourceStream, TestSourceStream>(
                    &mut rt::scoped(make_unique::<TestSourceStream>(TestSourceStream::new(
                        &raw mut chunks as *mut *const i8
                    )))
                    .0
                ),
                StreamedSourceEncoding::ONE_BYTE
            )
        );
        rt::scoped!(UniquePtrScriptStreamingTask, task = UniquePtrScriptStreamingTask::with_p(ScriptCompiler::start_streaming(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source, ScriptType::Classic, ScriptCompiler::CONSUME_COMPILE_HINTS, Some(compile_hints_callback), &raw mut compile_hints as *mut rt::c_void)));
        // TestSourceStream::get_more_data won't block, so it's OK to just join the
        // background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        UniquePtrScriptStreamingTask::reset_ptr(&raw mut task, std::ptr::null_mut::<ScriptStreamingTask>());
        rt::scoped!(
            UniquePtrI8Array,
            full_source =
                UniquePtrI8Array::with_ptr(TestSourceStream::full_source_string(&raw mut chunks as *mut *const i8))
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile_streamed_source(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), source, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, full_source.get()), origin));
        let result = Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        525,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        527,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        528,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_streaming_compile_hints_test_test_info() {
    *COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestStreamingCompileHintsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StreamingCompileHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    485,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                485,
            ),
            UniquePtrCompileHintsTestStreamingCompileHintsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestStreamingCompileHintsTest>>(TestFactoryImplVtable::<CompileHintsTestStreamingCompileHintsTest>::new_compile_hints_test_streaming_compile_hints_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestStreamingCompileHintsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestStreamingCompileHintsTestVtable {
        destroy: CompileHintsTestStreamingCompileHintsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestStreamingCompileHintsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestStreamingCompileHintsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentBasicTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"//# allFunctionsCalledOnLoad\nfunction f1() {}\nlet f2 = function() { }".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        552,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        554,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f2".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        555,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f2\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_basic_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    531,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                531,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentBasicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentBasicTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsMagicCommentBasicTest>::new_compile_hints_test_compile_hints_magic_comment_basic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentBasicTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentBasicTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"//# allFunctionsCalledOnLoad\nf1 = () => {};\nclass C { f2() { } set f3(x) { } }\no = { get f4() { } };\n".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        580,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        581,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"C.prototype.f2".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        582,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"C.prototype.f2\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        584,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled( \"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set\")"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"Object.getOwnPropertyDescriptor(o, 'f4').get".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"Object.getOwnPropertyDescriptor(o, 'f4').get\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_different_function_types_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentDifferentFunctionTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                558,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest>::new_compile_hints_test_compile_hints_magic_comment_different_function_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_DIFFERENT_FUNCTION_TYPES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentDifferentFunctionTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"function f1() {}\n//# allFunctionsCalledOnLoad\nfunction f2() {}".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        610,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        612,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
        // Compile hint between functions is not picked up.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f2\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_between_functions_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentBetweenFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    589,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                589,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest>,
                >(TestFactoryImplVtable::<
                    CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest,
                >::new_compile_hints_test_compile_hints_magic_comment_between_functions_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_BETWEEN_FUNCTIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentBetweenFunctionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentInvalidTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentInvalidTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        // Not a valid compile
        // hint.
        // Not a valid compile hint.
        let code: *const i8 =
            c"//# allFunctionsCalledOnLoadAndSomeStuffAfter\n//@ allFunctionsCalledOnLoad\nfunction f1() {}".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
        // Retrieve the function object for f1.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_invalid_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentInvalidTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentInvalid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    617,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                617,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                617,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentInvalidTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentInvalidTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsMagicCommentInvalidTest>::new_compile_hints_test_compile_hints_magic_comment_invalid_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentInvalidTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentInvalidTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentInvalidTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentInvalidTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentInvalidTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl ScriptTestCompileHintsMagicCommentInvalid2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Two byte character
        let code: *const i8 = c"//# functionsCalledOnLoad=π\nfunction f1() {}".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        668,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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

pub static SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_script_test_compile_hints_magic_comment_invalid2_test_test_info() {
    *SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestCompileHintsMagicCommentInvalid2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentInvalid2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    648,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                648,
            ),
            UniquePtrScriptTestCompileHintsMagicCommentInvalid2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestCompileHintsMagicCommentInvalid2Test>>(TestFactoryImplVtable::<ScriptTestCompileHintsMagicCommentInvalid2Test>::new_script_test_compile_hints_magic_comment_invalid2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestCompileHintsMagicCommentInvalid2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_COMPILE_HINTS_MAGIC_COMMENT_INVALID2_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://issues.chromium.org/issues/351876778 , repurposed
        // for the per-function version, since the per-file version no longer has the
        // "value" field which could be two byte.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestCompileHintsMagicCommentInvalid2TestVtable {
        destroy: ScriptTestCompileHintsMagicCommentInvalid2Test::destroy,
        delete: |p0| unsafe {
            ScriptTestCompileHintsMagicCommentInvalid2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestCompileHintsMagicCommentInvalid2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"//# allFunctionsCalledOnLoad\nfunction f1() {}".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        // Not enabling the magic comment with compile options!
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        691,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_not_enabled_by_compile_options_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentNotEnabledByCompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                671,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest>::new_compile_hints_test_compile_hints_magic_comment_not_enabled_by_compile_options_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentNotEnabledByCompileOptionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestStreamingCompileHintsMagicTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestStreamingCompileHintsMagicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        // Consume compile hints.
        let mut chunks: [*const i8; 5] = [
            c"//# allFunctionsCalled".as_ptr(),
            c"OnLoad\n".as_ptr(),
            c"function func1() {} function fu".as_ptr(),
            c"nc2() {}".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        rt::object!(
            source = StreamedSource::construct_external_source_stream(
                UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrTestSourceStream, TestSourceStream>(
                    &mut rt::scoped(make_unique::<TestSourceStream>(TestSourceStream::new(
                        &raw mut chunks as *mut *const i8
                    )))
                    .0
                ),
                StreamedSourceEncoding::ONE_BYTE
            )
        );
        rt::scoped!(UniquePtrScriptStreamingTask, task = UniquePtrScriptStreamingTask::with_p(ScriptCompiler::start_streaming(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), source, ScriptType::Classic, ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT, None, std::ptr::null_mut::<rt::c_void>())));
        // TestSourceStream::get_more_data won't block, so it's OK to just join the
        // background task.
        StreamerThread::start_thread_for_task_and_join(task.get());
        UniquePtrScriptStreamingTask::reset_ptr(&raw mut task, std::ptr::null_mut::<ScriptStreamingTask>());
        rt::scoped!(
            UniquePtrI8Array,
            full_source =
                UniquePtrI8Array::with_ptr(TestSourceStream::full_source_string(&raw mut chunks as *mut *const i8))
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile_streamed_source(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), source, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, full_source.get()), origin));
        let result = Script::run(
            Local::<Script>::arrow(&raw const script),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        727,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        729,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"func2".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        730,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_streaming_compile_hints_magic_test_test_info() {
    *COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestStreamingCompileHintsMagicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StreamingCompileHintsMagic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    694,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                694,
            ),
            UniquePtrCompileHintsTestStreamingCompileHintsMagicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestStreamingCompileHintsMagicTest>>(TestFactoryImplVtable::<CompileHintsTestStreamingCompileHintsMagicTest>::new_compile_hints_test_streaming_compile_hints_magic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestStreamingCompileHintsMagicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_STREAMING_COMPILE_HINTS_MAGIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestStreamingCompileHintsMagicTestVtable {
        destroy: CompileHintsTestStreamingCompileHintsMagicTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestStreamingCompileHintsMagicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestStreamingCompileHintsMagicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"// a single-line comment\n/* a multi-\nline comment */\n// another single-line comment\n//# allFunctionsCalledOnLoad\nfunction f1() {}".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::PRODUCE_COMPILE_HINTS | ScriptCompiler::FOLLOW_COMPILE_HINTS_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        757,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"f1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        759,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_magic_comment_after_comments_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsMagicCommentAfterCommentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsMagicCommentAfterComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    733,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                733,
            ),
            UniquePtrCompileHintsTestCompileHintsMagicCommentAfterCommentsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CompileHintsTestCompileHintsMagicCommentAfterCommentsTest>,
                >(TestFactoryImplVtable::<
                    CompileHintsTestCompileHintsMagicCommentAfterCommentsTest,
                >::new_compile_hints_test_compile_hints_magic_comment_after_comments_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsMagicCommentAfterCommentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_MAGIC_COMMENT_AFTER_COMMENTS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsMagicCommentAfterCommentsTestVtable {
        destroy: CompileHintsTestCompileHintsMagicCommentAfterCommentsTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsMagicCommentAfterCommentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsMagicCommentAfterCommentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        let code: *const i8 = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}".as_ptr();
        //                        ^ function position
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        786,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        788,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_2".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        789,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsPerFunctionMagicComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    762,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                762,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                762,
            ),
            UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsPerFunctionMagicCommentTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsPerFunctionMagicCommentTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentTestVtable {
        destroy: CompileHintsTestCompileHintsPerFunctionMagicCommentTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsPerFunctionMagicCommentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsPerFunctionMagicCommentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        let code: *const i8 = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=0GkF\nfunction test_function_1(test_param1) {}\nfunction test_function_2(test_param1) {}\nfunction test_function_3(test_param1) {}\nfunction test_function_4(test_param1) {}\nfunction test_function_5(test_param1) {}\nfunction test_function_6(test_param1) {}\nfunction test_function_7(test_param1) {}\n".as_ptr();
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        819,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_3".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_3\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_5".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_5\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_1".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_4".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_4\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_6".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        827,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_6\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_7".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_7\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_some_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsPerFunctionMagicCommentSome".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest>,
                >(TestFactoryImplVtable::<
                    CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest,
                >::new_compile_hints_test_compile_hints_per_function_magic_comment_some_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_SOME_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTestVtable {
        destroy: CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsPerFunctionMagicCommentSomeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        //                    ^ function position
        // Encodes positions 24 and 63
        //                      ^ function position
        let code: *const i8 = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}//# functionsCalledOnLoad=wBuC\nfunction test_function_3(test_param3) {}\nlet test_function_4 = (test_param4) => {}".as_ptr();
        //                        ^ function position
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::FOLLOW_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        860,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_1".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        862,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_2".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_3".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        864,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_3\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_4".as_ptr()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_4\")".as_ptr(),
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
    }
}

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_continued_test_test_info() {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsPerFunctionMagicCommentContinued".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    831,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                831,
            ),
            UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_continued_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_CONTINUED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
    type_info: std::ptr::null(),
    slots: CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTestVtable {
        destroy: CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest::destroy,
        delete: |p0| unsafe {
            CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CompileHintsTestCompileHintsPerFunctionMagicCommentContinuedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    pub base: CompileHintsTest,
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    url
                )),
                13,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        // Run the top level code.
        // Encodes positions 24 and 63
        //                      ^ function position
        let code: *const i8 = c"// a comment here tests that the positions are handled correctly asbeing relative to the compile hints comment end position\n//# functionsCalledOnLoad=wBuC\nfunction test_function_1(test_param1) {}\nlet test_function_2 = (test_param2) => {}".as_ptr();
        //                        ^ function position
        rt::scoped!(ScriptCompilerSource, script_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, code), origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        let result = Script::run(Local::<Script>::arrow(&raw const script), context);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(result.is_empty()),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        892,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_1".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        894,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(CompileHintsTest::function_is_compiled(
                        this as *mut CompileHintsTest,
                        c"test_function_2".as_ptr()
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        895,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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

pub static COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_compile_hints_test_compile_hints_per_function_magic_comment_not_enabled_by_compile_options_test_test_info()
 {
    *COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    869,
                );
                t_2.live()
            },
            get_type_id_compile_hints_test(),
            SuiteApiResolver::<CompileHintsTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                869,
            ),
            SuiteApiResolver::<CompileHintsTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                869,
            ),
            UniquePtrCompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest>>(TestFactoryImplVtable::<CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest>::new_compile_hints_test_compile_hints_per_function_magic_comment_not_enabled_by_compile_options_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompileHintsTest::construct(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) = &raw const COMPILE_HINTS_TEST_COMPILE_HINTS_PER_FUNCTION_MAGIC_COMMENT_NOT_ENABLED_BY_COMPILE_OPTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CompileHintsTest::destroy(this as *mut CompileHintsTest); }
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
        type_info: std::ptr::null(),
        slots: CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTestVtable {
            destroy: CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest::destroy,
            delete: |p0| unsafe {
                CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: CompileHintsTestCompileHintsPerFunctionMagicCommentNotEnabledByCompileOptionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HISTOGRAM_RECORDER_MUTEX.p()));
        MapI32VectorUniquePtr::clear_4(HISTOGRAM_RECORDER_HISTOGRAMS.p());
    }

    #[inline]
    pub unsafe fn create_histogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HISTOGRAM_RECORDER_MUTEX.p()));
        let entry: *mut UniquePtrI32Vector = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            MapI32VectorUniquePtr::index_move_2(HISTOGRAM_RECORDER_HISTOGRAMS.p(), t.live())
        };
        if !(*entry).to_bool() {
            UniquePtrI32Vector::assign_move_i32(
                entry,
                &mut rt::scoped(make_unique::<VectorI32Allocator>(VectorI32Allocator::new())).0,
            );
        }
        (*entry).get() as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn add_histogram_sample(histogram: *mut rt::c_void, sample: i32) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HISTOGRAM_RECORDER_MUTEX.p()));
        VectorI32Allocator::push_back(histogram as *mut VectorI32Allocator, sample);
    }

    #[inline]
    pub unsafe fn count(name: *const i8) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HISTOGRAM_RECORDER_MUTEX.p()));
        let it = MapI32VectorUniquePtr::find_less::<*const i8>(HISTOGRAM_RECORDER_HISTOGRAMS.p(), &raw const name);
        if eq::<
            basic_string<i8>,
            UniquePtrI32Vector,
            __tree_node<ValueTypeI32VectorUniquePtr, PairStringBasicStringConstI32VectorUniquePtr>,
        >(it, MapI32VectorUniquePtr::end(HISTOGRAM_RECORDER_HISTOGRAMS.p()))
            || !(*__map_iterator::<TreeIteratorI32VectorUniquePtr>::arrow(&raw const it)).second.to_bool()
        {
            return 0;
        }
        VectorI32Allocator::size(
            (*__map_iterator::<TreeIteratorI32VectorUniquePtr>::arrow(&raw const it)).second.arrow(),
        )
    }
}

pub static HISTOGRAM_RECORDER_MUTEX: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_histogram_recorder_mutex() {
    Mutex::construct(HISTOGRAM_RECORDER_MUTEX.p());
    rt::at_exit!(HISTOGRAM_RECORDER_MUTEX.p());
}

pub static HISTOGRAM_RECORDER_HISTOGRAMS: rt::Global<MapI32VectorUniquePtr> = rt::Global::zeroed();

pub unsafe fn start_histogram_recorder_histograms() {
    MapI32VectorUniquePtr::construct(HISTOGRAM_RECORDER_HISTOGRAMS.p());
    rt::at_exit!(HISTOGRAM_RECORDER_HISTOGRAMS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeThread {
    pub base: Thread,
    pub task: UniquePtrConsumeCodeCacheTask,
}

impl OffThreadDeserializeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const OFF_THREAD_DESERIALIZE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrConsumeCodeCacheTask::destroy_2::<()>(&raw mut (*this).task);
        Thread::destroy(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ConsumeCodeCacheTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"OffThreadDeserializeThread".as_ptr(), 0));
        (*this).base.vptr = &raw const OFF_THREAD_DESERIALIZE_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).task = UniquePtrConsumeCodeCacheTask::with_p(task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ConsumeCodeCacheTask::run((*this).task.arrow()); }

    #[inline]
    pub unsafe fn take_task(this: *mut Self) -> UniquePtrConsumeCodeCacheTask {
        UniquePtrConsumeCodeCacheTask::new_move(&raw mut (*this).task)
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
    unsafe fn destroy(this: *mut OffThreadDeserializeThread) { OffThreadDeserializeThread::destroy(this) }
}

pub static OFF_THREAD_DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<OffThreadDeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OffThreadDeserializeThreadVtable {
            destroy: OffThreadDeserializeThread::destroy,
            delete: |p0| unsafe {
                OffThreadDeserializeThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: OffThreadDeserializeThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTestCompileAndDeserializeHistogramsTest {
    pub base: ScriptTest,
}

impl ScriptTestCompileAndDeserializeHistogramsTest {
    pub unsafe fn test_body(this: *mut Self) {
        HistogramRecorder::reset();
        Isolate::set_create_histogram_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(HistogramRecorder::create_histogram),
        );
        Isolate::set_add_histogram_sample_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(HistogramRecorder::add_histogram_sample),
        );
        rt::local!(
            classic_origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"classic.js".as_ptr()
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::local!(
            module_origin = ScriptOrigin::construct(
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"module.mjs".as_ptr()
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                true,
                Local::<Data>::new()
            )
        );
        // 1. Main-thread classic script compile.
        let classic_code: *const i8 = c"function classic_fn() { return 1; }".as_ptr();
        rt::scoped!(ScriptCompilerSource, classic_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, classic_code), classic_origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let classic_script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::v8_context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut classic_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        rt::scoped!(
            UniquePtrCachedData,
            classic_cache =
                UniquePtrCachedData::with_p(ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<
                    Script,
                >::arrow(
                    &raw const classic_script
                ))))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        975,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        977,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        979,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        981,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        983,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 2. Main-thread module script compile.
        let module_code: *const i8 = c"export function module_fn() { return 2; }".as_ptr();
        rt::scoped!(ScriptCompilerSource, module_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, module_code), module_origin, std::ptr::null_mut::<CachedData>(), std::ptr::null_mut::<ConsumeCodeCacheTask>()));
        let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            &raw mut module_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ));
        rt::scoped!(
            UniquePtrCachedData,
            module_cache = UniquePtrCachedData::with_p(ScriptCompiler::create_code_cache_unbound_module_script(
                Module::get_unbound_module_script(Local::<Module>::arrow(&raw const module))
            ))
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        999,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1001,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1003,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1005,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1007,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 3. Main-thread classic script deserialize.
        CompilationCache::clear(isolate::Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let cached_data = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(
                cached_data,
                (*classic_cache.arrow()).data,
                (*classic_cache.arrow()).length,
                BufferPolicy::BufferNotOwned,
            );
            rt::scoped!(ScriptCompilerSource, cached_classic_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, classic_code), classic_origin, cached_data, std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut cached_classic_source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ScriptCompilerSource::get_cached_data(&raw const cached_classic_source)).rejected
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1020,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cached_classic_source.GetCachedData()->rejected".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1023,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1025,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1027,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1029,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1031,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1033,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &3,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1034,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1036,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1038,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1040,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 4. Main-thread module script deserialize.
        CompilationCache::clear(isolate::Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let cached_data = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(
                cached_data,
                (*module_cache.arrow()).data,
                (*module_cache.arrow()).length,
                BufferPolicy::BufferNotOwned,
            );
            rt::scoped!(ScriptCompilerSource, cached_module_source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, module_code), module_origin, cached_data, std::ptr::null_mut::<ConsumeCodeCacheTask>()));
            MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut cached_module_source, ScriptCompiler::CONSUME_CODE_CACHE, NoCacheReason::NoCacheNoReason));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ScriptCompilerSource::get_cached_data(&raw const cached_module_source)).rejected
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1053,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cached_module_source.GetCachedData()->rejected".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1056,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1058,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1060,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1062,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1064,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1066,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &4,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1067,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1069,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1071,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1073,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 5. Background streaming classic script compile.
        {
            let mut chunks: [*const i8; 2] =
                [c"function streamed_classic() { return 3; }".as_ptr(), std::ptr::null::<i8>()];
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrTestSourceStream, TestSourceStream>(
                        &mut rt::scoped(make_unique::<TestSourceStream>(TestSourceStream::new(
                            &raw mut chunks as *mut *const i8
                        )))
                        .0
                    ),
                    StreamedSourceEncoding::ONE_BYTE
                )
            );
            rt::scoped!(
                UniquePtrScriptStreamingTask,
                task =
                    UniquePtrScriptStreamingTask::with_p(
                        ScriptCompiler::start_streaming(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            streamed_source,
                            ScriptType::Classic,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                            None,
                            std::ptr::null_mut::<rt::c_void>()
                        )
                    )
            );
            StreamerThread::start_thread_for_task_and_join(task.get());
            UniquePtrScriptStreamingTask::reset_ptr(&raw mut task, std::ptr::null_mut::<ScriptStreamingTask>());
            rt::scoped!(
                UniquePtrI8Array,
                full_source =
                    UniquePtrI8Array::with_ptr(TestSourceStream::full_source_string(&raw mut chunks as *mut *const i8))
            );
            MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile_streamed_source(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), streamed_source, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, full_source.get()), classic_origin));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1096,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1098,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &5,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &3,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 6. Background streaming module script compile.
        {
            let mut chunks: [*const i8; 2] =
                [c"export function streamed_module() { return 4; }".as_ptr(), std::ptr::null::<i8>()];
            rt::object!(
                streamed_source = StreamedSource::construct_external_source_stream(
                    UniquePtrExternalSourceStream::from_unique_ptr::<UniquePtrTestSourceStream, TestSourceStream>(
                        &mut rt::scoped(make_unique::<TestSourceStream>(TestSourceStream::new(
                            &raw mut chunks as *mut *const i8
                        )))
                        .0
                    ),
                    StreamedSourceEncoding::ONE_BYTE
                )
            );
            rt::scoped!(
                UniquePtrScriptStreamingTask,
                task =
                    UniquePtrScriptStreamingTask::with_p(
                        ScriptCompiler::start_streaming(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            streamed_source,
                            ScriptType::Module,
                            ScriptCompiler::NO_COMPILE_OPTIONS,
                            None,
                            std::ptr::null_mut::<rt::c_void>()
                        )
                    )
            );
            StreamerThread::start_thread_for_task_and_join(task.get());
            UniquePtrScriptStreamingTask::reset_ptr(&raw mut task, std::ptr::null_mut::<ScriptStreamingTask>());
            rt::scoped!(
                UniquePtrI8Array,
                full_source =
                    UniquePtrI8Array::with_ptr(TestSourceStream::full_source_string(&raw mut chunks as *mut *const i8))
            );
            MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module_context(WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::v8_context(this as *const WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), streamed_source, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, full_source.get()), module_origin));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &6,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &3,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &3,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 7. Background classic script deserialize.
        CompilationCache::clear(isolate::Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(
                deserialize_thread =
                    OffThreadDeserializeThread::construct(
                        ScriptCompiler::start_consuming_code_cache(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            make_unique_0_cached_data(
                                (*classic_cache.arrow()).data,
                                (*classic_cache.arrow()).length,
                                BufferPolicy::BufferNotOwned
                            )
                        )
                    )
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            let cached_data = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(
                cached_data,
                (*classic_cache.arrow()).data,
                (*classic_cache.arrow()).length,
                BufferPolicy::BufferNotOwned,
            );
            rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, classic_code), classic_origin, cached_data, UniquePtrConsumeCodeCacheTask::release(&mut rt::scoped(OffThreadDeserializeThread::take_task(deserialize_thread)).0)));
            MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::v8_context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1164,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"source.GetCachedData()->rejected".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")".as_ptr(), &1, &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr()));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")"
                    .as_ptr(),
                &0,
                &HistogramRecorder::count(
                    c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &3,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 8. Background module script deserialize.
        CompilationCache::clear(isolate::Isolate::compilation_cache(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(
                deserialize_thread =
                    OffThreadDeserializeThread::construct(
                        ScriptCompiler::start_consuming_code_cache(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            make_unique_0_cached_data(
                                (*module_cache.arrow()).data,
                                (*module_cache.arrow()).length,
                                BufferPolicy::BufferNotOwned
                            )
                        )
                    )
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            let cached_data = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
            CachedData::construct(
                cached_data,
                (*module_cache.arrow()).data,
                (*module_cache.arrow()).length,
                BufferPolicy::BufferNotOwned,
            );
            rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, module_code), module_origin, cached_data, UniquePtrConsumeCodeCacheTask::release(&mut rt::scoped(OffThreadDeserializeThread::take_task(deserialize_thread)).0)));
            MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut source, ScriptCompiler::CONSUME_CODE_CACHE, NoCacheReason::NoCacheNoReason));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected
                        ),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, gtest_message::Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        gtest_message::Message::construct(t.p());
                        let a = t.live() as *const gtest_message::Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            1205,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"source.GetCachedData()->rejected".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"1u".as_ptr(), c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")".as_ptr(), &1, &HistogramRecorder::count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr()));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")"
                    .as_ptr(),
                &1,
                &HistogramRecorder::count(
                    c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &4,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        Isolate::set_create_histogram_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
        );
        Isolate::set_add_histogram_sample_function(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            None,
        );
        HistogramRecorder::reset();
    }
}

pub static SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_script_test_compile_and_deserialize_histograms_test_test_info() {
    *SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrScriptTestCompileAndDeserializeHistogramsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompileAndDeserializeHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            get_type_id_script_test(),
            SuiteApiResolver::<ScriptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<ScriptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                955,
            ),
            UniquePtrScriptTestCompileAndDeserializeHistogramsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ScriptTestCompileAndDeserializeHistogramsTest>>(TestFactoryImplVtable::<ScriptTestCompileAndDeserializeHistogramsTest>::new_script_test_compile_and_deserialize_histograms_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTestCompileAndDeserializeHistogramsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ScriptTest::construct(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const SCRIPT_TEST_COMPILE_AND_DESERIALIZE_HISTOGRAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ScriptTest::destroy(this as *mut ScriptTest); }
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
    type_info: std::ptr::null(),
    slots: ScriptTestCompileAndDeserializeHistogramsTestVtable {
        destroy: ScriptTestCompileAndDeserializeHistogramsTest::destroy,
        delete: |p0| unsafe {
            ScriptTestCompileAndDeserializeHistogramsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ScriptTestCompileAndDeserializeHistogramsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
