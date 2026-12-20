// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-script-unittest.cc

use crate::builtin_definitions::builtin;
use crate::imports::{strcmp, strncmp};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{String_, String__Utf8Value, new_string_type};
use crate::include::v8_promise::Promise;
use crate::include::v8_script::{
    CompileHintsCollector, Module, Script, ScriptCompiler, ScriptCompiler_CachedData,
    ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_ScriptStreamingTask, ScriptCompiler_Source,
    ScriptCompiler_StreamedSource, UnboundScript, script_type,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3053_33053, __Cr_unique_ptr_4959_f059dd6acbfc4959, __Cr_unique_ptr_5317_75317,
    __Cr_unique_ptr_7dd3_57dd3, __Cr_unique_ptr_c8f6_7c8f6, __Cr_unique_ptr_dad1_edad1,
    __Cr_unique_ptr_f5aa_37bf59f97065f5aa, make_unique_T_712, unique_ptr_0dd7, unique_ptr_214d, unique_ptr_47cd,
    unique_ptr_514f, unique_ptr_5753, unique_ptr_609c, unique_ptr_626e, unique_ptr_7625, unique_ptr_7711,
    unique_ptr_7ae9, unique_ptr_8d0e, unique_ptr_8de0, unique_ptr_CachedData, unique_ptr_ConsumeCodeCacheTask,
    unique_ptr_ExternalSourceStream, unique_ptr_ScriptStreamingTask, unique_ptr_a87c, unique_ptr_aa80, unique_ptr_aac8,
    unique_ptr_b159, unique_ptr_b15d, unique_ptr_c187, unique_ptr_fd91, unique_ptr_i8_array, unique_ptr_vector_i32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_5040, __tree_node_f348};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_cca7};
use crate::lib::__vector::vector::{vector_i32, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_string_unique_ptr_vector_i32};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_i32_ptr_i32;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::streaming_helper::TestSourceStream;
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_const_i8_ptr_string_ref, CmpEQImpl_string_ref_string_ref};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_CachedData_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CompileHintsTest, GetTypeId_ScriptTest,
};
use crate::test_::unittests::test_utils::{
    StreamerThread, WithContextMixin, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn ValueEqualsString(isolate: *mut Isolate, lhs: Local<Value>, rhs: *const i8) -> bool {
    rt::check!(!lhs.base.base.IsEmpty(), V8_Fatal, c"!lhs.IsEmpty()");
    rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const lhs)), V8_Fatal, c"lhs->IsString()");
    rt::local!(utf8_lhs, String__Utf8Value);
    String__Utf8Value::ctor(utf8_lhs, isolate, lhs);
    let _utf8_lhs = rt::guard(utf8_lhs);
    strcmp(rhs, String__Utf8Value::op_deref(utf8_lhs)) == 0
}

pub unsafe fn from_v8_string(ret: *mut string, isolate: *mut Isolate, str_: Local<String_>) {
    rt::local!(utf8, String__Utf8Value);
    String__Utf8Value::ctor(utf8, isolate, Local::<Value>::new_T_373::<String_>(str_));
    let _utf8 = rt::guard(utf8);
    string::ctor_0(ret, String__Utf8Value::op_deref(utf8), rt::zeroed!(allocator<i8>));
}

pub unsafe fn ResolveToTopLevelAwait(
    context: Local<Context>,
    specifier: Local<String_>,
    assertions: Local<FixedArray>,
    referrer: Local<Module>,
) -> MaybeLocal<Module> {
    let isolate = Isolate::GetCurrent();
    rt::local!(origin, ScriptOrigin);
    ScriptOrigin::ctor(
        origin,
        Local::<Value>::new_T_373::<String_>(specifier),
        0,
        0,
        false,
        -1,
        Local::<Value>::new(),
        false,
        false,
        true,
        Local::<Data>::new(),
    );
    rt::local!(specifier_string, String__Utf8Value);
    String__Utf8Value::ctor(specifier_string, isolate, Local::<Value>::new_T_373::<String_>(specifier));
    let _specifier_string = rt::guard(specifier_string);
    rt::local!(source_string, string);
    string::ctor_0(source_string, c"const promise = new Promise((resolve, reject) => {\n  if (should_resolve) {\n    resolve();\n  }\n});\nawait promise;\n".as_ptr(), rt::zeroed!(allocator<i8>));
    let _source_string = rt::guard(source_string);
    if strncmp(String__Utf8Value::op_deref(specifier_string), c"stall".as_ptr(), 5) == 0 {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"const should_resolve = false;\n".as_ptr(), source_string);
            string::__Cr_op_assign_string_ref_7549b(source_string, t_1.live());
        }
    } else if strncmp(String__Utf8Value::op_deref(specifier_string), c"resolve".as_ptr(), 7) == 0 {
        {
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"const should_resolve = true;\n".as_ptr(), source_string);
            string::__Cr_op_assign_string_ref_7549b(source_string, t_2.live());
        }
    } else {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            string::__Cr_c_str_const_e0295(source_string),
            new_string_type::kNormal,
            -1,
        )),
        origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _source = rt::guard(&raw mut source);
    let res = ScriptCompiler::CompileModule(
        isolate,
        &raw mut source,
        ScriptCompiler::kNoCompileOptions,
        ScriptCompiler::kNoCacheNoReason,
    );
    res
}

pub unsafe fn ResolveToTopLevelAwait_plain(p0: usize, p1: usize, p2: usize, p3: usize) -> MaybeLocal<Module> {
    ResolveToTopLevelAwait(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest {
    pub base: WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_vtable {
    pub destroy: unsafe fn(*mut ScriptTest),
    pub delete: unsafe fn(*mut ScriptTest),
    pub SetUp: unsafe fn(*mut ScriptTest),
    pub TearDown: unsafe fn(*mut ScriptTest),
    pub TestBody: unsafe fn(*mut ScriptTest),
    pub Setup: unsafe fn(*mut ScriptTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_VTABLE: rt::Const<(rt::VTable<ScriptTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_vtable {
        destroy: ScriptTest::dtor,
        delete: |p0| unsafe {
            ScriptTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const ScriptTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn TestGetStalledTopLevelAwaitMessage(
        this: *mut Self,
        source_str: *const i8,
        expected_stalled: *mut vector_string,
    ) {
        let _iscope =
            rt::scoped(Isolate_Scope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )));
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(cscope, Context_Scope);
        Context_Scope::ctor(cscope, context);
        let _cscope = rt::guard(cscope);
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"root.mjs".as_ptr(),
                ),
            ),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                source_str,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let root = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            Module::v8_InstantiateModule_Local_Context_fn_fn_5d8f8(
                Local::<Module>::op_arrow(&raw const root),
                context,
                Some(ResolveToTopLevelAwait_plain),
                None
            )
            .FromMaybe(&false),
            V8_Fatal,
            c"root->InstantiateModule(context, ResolveToTopLevelAwait) .FromMaybe(false)"
        );
        let promise = MaybeLocal::<Promise>::ToLocalChecked(&mut Module::Evaluate(
            Local::<Module>::op_arrow(&raw const root),
            context,
        ))
        .v8_As_const_432_aaad3();
        Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            if vector_string::size(expected_stalled) > 0 { Promise::kPending } else { Promise::kFulfilled },
            Promise::State(Local::<Promise>::op_arrow(&raw const promise)),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_stalled.size() > 0 ? v8::Promise::PromiseState::kPending : v8::Promise::PromiseState::kFulfilled == promise->State()");
        rt::local!(parts, pair_cca7);
        Module::GetStalledTopLevelAwaitMessages(
            parts,
            Local::<Module>::op_arrow(&raw const root),
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _parts = rt::guard(parts);
        let stalled_modules = __Cr_get_T_610_8d36b::<LocalVector<Module>, LocalVector<Message>>(parts);
        let stalled_messages = __Cr_get_T_610_04e97::<LocalVector<Module>, LocalVector<Message>>(parts);
        let _cmp =
            CmpEQImpl_usize_usize(vector_string::size(expected_stalled), LocalVector::<Module>::size(stalled_modules));
        rt::check!(_cmp, V8_Fatal, c"expected_stalled.size() == stalled_modules.size()");
        let _cmp = CmpEQImpl_usize_usize(
            vector_string::size(expected_stalled),
            LocalVector::<Message>::size(stalled_messages),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_stalled.size() == stalled_messages.size()");
        let mut i: usize = 0;
        while i < vector_string::size(expected_stalled) {
            let message = *LocalVector::<Message>::op_index(stalled_messages, i);
            let _cmp: bool = {
                rt::temp!(t_1, string);
                CmpEQImpl_const_i8_ptr_string_ref(c"Top-level await promise never resolved".as_ptr(), {
                    from_v8_string(
                        t_1.p(),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        Message::Get(Local::<Message>::op_arrow(&raw const message)),
                    );
                    t_1.live()
                })
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"\"Top-level await promise never resolved\" == from_v8_string(isolate(), message->Get())"
            );
            let _cmp: bool = {
                rt::temp!(t_2, string);
                CmpEQImpl_string_ref_string_ref(vector_string::op_index(expected_stalled, i), {
                    from_v8_string(
                        t_2.p(),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        Message::GetScriptResourceName(Local::<Message>::op_arrow(&raw const message))
                            .v8_As_const_432_fa655::<String_>(),
                    );
                    t_2.live()
                })
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"expected_stalled[i] == from_v8_string(isolate(), message->GetScriptResourceName().As<String>())"
            );
            let _cmp: bool = {
                let mut t_4 = rt::room!(MaybeLocal<String_>);
                rt::temp!(t_3, string);
                CmpEQImpl_const_i8_ptr_string_ref(c"await promise;".as_ptr(), {
                    from_v8_string(
                        t_3.p(),
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        MaybeLocal::<String_>::ToLocalChecked({
                            t_4 = Message::GetSourceLine(Local::<Message>::op_arrow(&raw const message), context);
                            &raw mut t_4
                        }),
                    );
                    t_3.live()
                })
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"\"await promise;\" == from_v8_string(isolate(), message->GetSourceLine(context).ToLocalChecked())"
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                7,
                Maybe::<i32>::v8_ToChecked_const_dd023(&Message::GetLineNumber(
                    Local::<Message>::op_arrow(&raw const message),
                    context,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"7 == message->GetLineNumber(context).ToChecked()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                Maybe::<i32>::v8_ToChecked_const_dd023(&Message::GetStartColumn_Local_Context(
                    Local::<Message>::op_arrow(&raw const message),
                    context,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == message->GetStartColumn(context).ToChecked()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                1,
                Maybe::<i32>::v8_ToChecked_const_dd023(&Message::GetEndColumn_Local_Context(
                    Local::<Message>::op_arrow(&raw const message),
                    context,
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"1 == message->GetEndColumn(context).ToChecked()");
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest),
    pub delete: unsafe fn(*mut CompileHintsTest),
    pub SetUp: unsafe fn(*mut CompileHintsTest),
    pub TearDown: unsafe fn(*mut CompileHintsTest),
    pub TestBody: unsafe fn(*mut CompileHintsTest),
    pub Setup: unsafe fn(*mut CompileHintsTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_VTABLE: rt::Const<(rt::VTable<CompileHintsTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_vtable {
        destroy: CompileHintsTest::dtor,
        delete: |p0| unsafe {
            CompileHintsTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) = &raw const CompileHintsTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }

    #[inline]
    pub unsafe fn ProduceCompileHintsHelper(
        ret: *mut vector_i32,
        this: *mut Self,
        sources: initializer_list<*const i8>,
    ) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut top_level_script = Local::<Script>::new();
        let mut first = true;
        for source in rt::values(sources.begin(), sources.end()) {
            let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    source,
                ),
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source = rt::guard(&raw mut script_source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source,
                ScriptCompiler::kProduceCompileHints,
                ScriptCompiler::kNoCacheNoReason,
            ));
            if first {
                top_level_script = script;
                first = false;
            }
            let result = Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_1,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_1.p(),
                        );
                        let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            140,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        }
        CompileHintsCollector::GetCompileHints(
            ret,
            Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(Local::<Script>::op_arrow(
                &raw const top_level_script,
            ))),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        );
    }

    #[inline]
    pub unsafe fn FunctionIsCompiled(this: *mut Self, name: *const i8) -> bool {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                name,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let mut result = Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        let function = internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
            Utils::OpenHandle_Data_ptr(
                Local::<Value>::op_deref(&MaybeLocal::<Value>::ToLocalChecked(&raw mut result)) as *const Data,
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        let builtin = Code::builtin_id(
            JSFunction::code(
                function.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
            )
            .op_arrow(),
        );
        builtin != builtin::CompileLazy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_UnboundScriptPosition_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_UnboundScriptPosition_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test),
    pub delete: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test),
    pub Setup: unsafe fn(*mut ScriptTest_UnboundScriptPosition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_UnboundScriptPosition_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_UnboundScriptPosition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_UnboundScriptPosition_Test_vtable {
        destroy: ScriptTest_UnboundScriptPosition_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_UnboundScriptPosition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_UnboundScriptPosition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_UnboundScriptPosition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_UnboundScriptPosition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"var foo;".as_ptr(),
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_are_ =
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ValueEqualsString(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        UnboundScript::GetScriptName(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(
                            Local::<Script>::op_arrow(&raw const script),
                        ))),
                        url,
                    )),
                    expected_result: true,
                };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        176,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ValueEqualsString( isolate(), script->GetUnboundScript()->GetScriptName(), url)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let unbound_script = Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script));
        let line_number = UnboundScript::GetLineNumber(Local::<UnboundScript>::op_arrow(&raw const unbound_script), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"13".as_ptr(),
                c"line_number".as_ptr(),
                &13,
                &raw const line_number,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let column_number =
            UnboundScript::GetColumnNumber(Local::<UnboundScript>::op_arrow(&raw const unbound_script), 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"column_number".as_ptr(),
                &0,
                &raw const column_number,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_8,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_10, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_8.p(),
                    );
                    let a_9 = t_8.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static ScriptTest_UnboundScriptPosition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_UnboundScriptPosition_Test_test_info_() {
    *ScriptTest_UnboundScriptPosition_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7625);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnboundScriptPosition".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_7625::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScriptTest_UnboundScriptPosition_Test>>(TestFactoryImpl::<
                        ScriptTest_UnboundScriptPosition_Test,
                    >::internal_new_09bfd(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_UnboundScriptPosition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetSourceMappingUrlFromComment_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetSourceMappingUrlFromComment_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test),
    pub delete: unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_GetSourceMappingUrlFromComment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_GetSourceMappingUrlFromComment_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_GetSourceMappingUrlFromComment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_GetSourceMappingUrlFromComment_Test_vtable {
        destroy: ScriptTest_GetSourceMappingUrlFromComment_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_GetSourceMappingUrlFromComment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_GetSourceMappingUrlFromComment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_GetSourceMappingUrlFromComment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_GetSourceMappingUrlFromComment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr(),
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_2 = rt::room!(Local<UnboundScript>);
                rt::temp!(t_1, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<11>(
                    &raw mut gtest_ar,
                    c"\"foo.js.map\"".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    c"foo.js.map".as_ptr() as *const [i8; 11],
                    {
                        from_v8_string(
                            t_1.p(),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            UnboundScript::GetSourceMappingURL(Local::<UnboundScript>::op_arrow({
                                t_2 = Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script));
                                &raw const t_2
                            }))
                            .v8_As_const_432_fa655::<String_>(),
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_3,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_5, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_3.p(),
                    );
                    let a_4 = t_3.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static ScriptTest_GetSourceMappingUrlFromComment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_GetSourceMappingUrlFromComment_Test_test_info_() {
    *ScriptTest_GetSourceMappingUrlFromComment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5317_75317);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetSourceMappingUrlFromComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                185,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                185,
            ),
            __Cr_unique_ptr_5317_75317::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_GetSourceMappingUrlFromComment_Test>>(
                    TestFactoryImpl::<ScriptTest_GetSourceMappingUrlFromComment_Test>::internal_new_466d5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_GetSourceMappingUrlFromComment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test),
    pub delete: unsafe fn(*mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test),
    pub Setup: unsafe fn(
        *mut ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_vtable {
        destroy: ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        let api_source_map: *const i8 = c"http://override/foo.js.map".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    api_source_map,
                ),
            ),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr(),
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_2 = rt::room!(Local<UnboundScript>);
                rt::temp!(t_1, string);
                EqHelper::Compare_const_i8_ptr_string(
                    &raw mut gtest_ar,
                    c"api_source_map".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    &raw const api_source_map,
                    {
                        from_v8_string(
                            t_1.p(),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            UnboundScript::GetSourceMappingURL(Local::<UnboundScript>::op_arrow({
                                t_2 = Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script));
                                &raw const t_2
                            }))
                            .v8_As_const_432_fa655::<String_>(),
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_3,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_5, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_3.p(),
                    );
                    let a_4 = t_3.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_test_info_() {
    *ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0dd7);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OriginSourceMapOverridesSourceMappingUrlComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_0dd7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test>,
                >(TestFactoryImpl::<
                    ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test,
                >::internal_new_7713e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_OriginSourceMapOverridesSourceMappingUrlComment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_IgnoreOriginSourceMapEmptyString_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_IgnoreOriginSourceMapEmptyString_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test),
    pub delete: unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_IgnoreOriginSourceMapEmptyString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_IgnoreOriginSourceMapEmptyString_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_IgnoreOriginSourceMapEmptyString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_IgnoreOriginSourceMapEmptyString_Test_vtable {
        destroy: ScriptTest_IgnoreOriginSourceMapEmptyString_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_IgnoreOriginSourceMapEmptyString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_IgnoreOriginSourceMapEmptyString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_IgnoreOriginSourceMapEmptyString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_IgnoreOriginSourceMapEmptyString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        let api_source_map: *const i8 = rt::EMPTY.as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    api_source_map,
                ),
            ),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"var foo;\n//# sourceMappingURL=foo.js.map".as_ptr(),
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_2 = rt::room!(Local<UnboundScript>);
                rt::temp!(t_1, string);
                EqHelper::Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415::<11>(
                    &raw mut gtest_ar,
                    c"\"foo.js.map\"".as_ptr(),
                    c"from_v8_string( isolate(), script->GetUnboundScript()->GetSourceMappingURL().As<String>())"
                        .as_ptr(),
                    c"foo.js.map".as_ptr() as *const [i8; 11],
                    {
                        from_v8_string(
                            t_1.p(),
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            ),
                            UnboundScript::GetSourceMappingURL(Local::<UnboundScript>::op_arrow({
                                t_2 = Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script));
                                &raw const t_2
                            }))
                            .v8_As_const_432_fa655::<String_>(),
                        );
                        t_1.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_3,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_5, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_3.p(),
                    );
                    let a_4 = t_3.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
    }
}

pub static ScriptTest_IgnoreOriginSourceMapEmptyString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_IgnoreOriginSourceMapEmptyString_Test_test_info_() {
    *ScriptTest_IgnoreOriginSourceMapEmptyString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c187);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IgnoreOriginSourceMapEmptyString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                219,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                219,
            ),
            unique_ptr_c187::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_IgnoreOriginSourceMapEmptyString_Test>>(
                    TestFactoryImpl::<ScriptTest_IgnoreOriginSourceMapEmptyString_Test>::internal_new_54675(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_IgnoreOriginSourceMapEmptyString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test),
    pub delete: unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_vtable {
        destroy: ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, [string; 1]);
            rt::temp!(t_1, vector_string);
            ScriptTest::TestGetStalledTopLevelAwaitMessage(this as *mut ScriptTest, c"import 'stall.mjs';".as_ptr(), {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_1.p(),
                    initializer_list::<string> {
                        __begin_: {
                            string::ctor_0(t_2.p() as *mut string, c"stall.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        } as *const string,
                        __size_: 1,
                    },
                );
                t_1.live()
            });
        }
    }
}

pub static ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_test_info_() {
    *ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47cd);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetSingleStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                237,
            ),
            unique_ptr_47cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test>>(
                    TestFactoryImpl::<ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test>::internal_new_2ee7a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_GetSingleStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test),
    pub delete: unsafe fn(*mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test),
    pub Setup: unsafe fn(
        *mut ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_vtable {
        destroy: ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, [string; 4]);
            rt::temp!(t_1, vector_string);
            ScriptTest::TestGetStalledTopLevelAwaitMessage(
                this as *mut ScriptTest,
                c"import 'stall.mjs';\nimport 'stall_2.mjs';\nimport 'stall_3.mjs';\nimport 'stall_4.mjs';\n".as_ptr(),
                {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<string> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut string;
                                string::ctor_0(a_3, c"stall.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                string::ctor_0(a_3.add(1), c"stall_2.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                string::ctor_0(a_3.add(2), c"stall_3.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                string::ctor_0(a_3.add(3), c"stall_4.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            } as *const string,
                            __size_: 4,
                        },
                    );
                    t_1.live()
                },
            );
        }
    }
}

pub static ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_test_info_() {
    *ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4959_f059dd6acbfc4959);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetMultipleStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                241,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                241,
            ),
            __Cr_unique_ptr_4959_f059dd6acbfc4959::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test>>(TestFactoryImpl::<ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test>::internal_new_882311934dbc68ea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_GetMultipleStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test),
    pub delete: unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_vtable {
        destroy: ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::temp!(t_2, [string; 2]);
            rt::temp!(t_1, vector_string);
            ScriptTest::TestGetStalledTopLevelAwaitMessage(
                this as *mut ScriptTest,
                c"import 'stall.mjs';\nimport 'resolve.mjs';\nimport 'stall_2.mjs';\nimport 'resolve.mjs';\n".as_ptr(),
                {
                    vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                        t_1.p(),
                        initializer_list::<string> {
                            __begin_: {
                                let a_3 = t_2.p() as *mut string;
                                string::ctor_0(a_3, c"stall.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                string::ctor_0(a_3.add(1), c"stall_2.mjs".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_2.live()
                            } as *const string,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            );
        }
    }
}

pub static ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_test_info_() {
    *ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7711);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetMixedStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                250,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                250,
            ),
            unique_ptr_7711::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test>>(
                    TestFactoryImpl::<ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test>::internal_new_9d261(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_GetMixedStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test),
    pub delete: unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_vtable {
        destroy: ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ScriptTest::TestGetStalledTopLevelAwaitMessage(
            this as *mut ScriptTest,
            c"import 'resolve.mjs';\nimport 'resolve_2.mjs';\nimport 'resolve_3.mjs';\n".as_ptr(),
            &mut rt::scoped(vector_string::new()).0,
        );
    }
}

pub static ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_test_info_() {
    *ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a87c);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetEmptyStalledTopLevelAwaitMessage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                259,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                259,
            ),
            unique_ptr_a87c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test>>(
                    TestFactoryImpl::<ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test>::internal_new_ce7ed(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_GetEmptyStalledTopLevelAwaitMessage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_ProduceCompileHints_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_ProduceCompileHints_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test),
    pub delete: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test),
    pub Setup: unsafe fn(*mut ScriptTest_ProduceCompileHints_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_ProduceCompileHints_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_ProduceCompileHints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_ProduceCompileHints_Test_vtable {
        destroy: ScriptTest_ProduceCompileHints_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_ProduceCompileHints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_ProduceCompileHints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_ProduceCompileHints_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_ProduceCompileHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let code: *const i8 = c"function lazy1() {} function lazy2() {} lazy1();".as_ptr();
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        // Test producing compile hints.
        {
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source,
                ScriptCompiler::kProduceCompileHints,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_1,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_3, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                284,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_4,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_4.p(),
                        );
                        let a_5 = t_4.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            289,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_2 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &1,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_8,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_10, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                293,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        vector_i32::op_index(compile_hints, 0),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_11,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_13, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_11.p());
                            let a_12 = t_11.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_13.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                294,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_13.live(), a_12);
                        }
                    }
                }
            }
            // The previous data is still there if we retrieve compile hints again.
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_3 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &1,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_14,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_16, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_14.p());
                            let a_15 = t_14.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_16.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                301,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        vector_i32::op_index(compile_hints, 0),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_17,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_19, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_19.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                302,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
            }
            // Call the other lazy function and retrieve compile hints again.
            let code2: *const i8 = c"lazy2();".as_ptr();
            let mut script_source2 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    code2,
                ),
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source2 = rt::guard(&raw mut script_source2);
            let script2 = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source2,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result2 = Script::Run(Local::<Script>::op_arrow(&raw const script2), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result2.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_20,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_23, string);
                        rt::temp!(t_22, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_20.p(),
                        );
                        let a_21 = t_20.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_22.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            313,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_23.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_23.live()
                            }),
                        );
                        AssertHelper::op_assign(t_22.live(), a_21);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_4 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &2,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_24,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_26, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                317,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"14".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &14,
                        vector_i32::op_index(compile_hints, 0),
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_27,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_29, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_27.p());
                            let a_28 = t_27.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_29.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                318,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_29.live(), a_28);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"34".as_ptr(),
                        c"compile_hints[1]".as_ptr(),
                        &34,
                        vector_i32::op_index(compile_hints, 1),
                    );
                    let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_30,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_32, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_30.p());
                            let a_31 = t_30.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_32.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                319,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_32.live(), a_31);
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
            let mut nohints_script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    nohints_code,
                ),
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _nohints_script_source = rt::guard(&raw mut nohints_script_source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut nohints_script_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_5 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_33,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_35, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                338,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
            }
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_36,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_39, string);
                        rt::temp!(t_38, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_36.p(),
                        );
                        let a_37 = t_36.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_38.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            343,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_39.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_39.live()
                            }),
                        );
                        AssertHelper::op_assign(t_38.live(), a_37);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_6 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_40,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_42, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_40.p());
                            let a_41 = t_40.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_42.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                347,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_42.live(), a_41);
                        }
                    }
                }
            }
        }
    }
}

pub static ScriptTest_ProduceCompileHints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_ProduceCompileHints_Test_test_info_() {
    *ScriptTest_ProduceCompileHints_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_626e);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProduceCompileHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                267,
            ),
            unique_ptr_626e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ScriptTest_ProduceCompileHints_Test>>(TestFactoryImpl::<
                        ScriptTest_ProduceCompileHints_Test,
                    >::internal_new_db257(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_ProduceCompileHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_ProduceCompileHintsForArrowFunctions_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_ProduceCompileHintsForArrowFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test),
    pub delete: unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_ProduceCompileHintsForArrowFunctions_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_ProduceCompileHintsForArrowFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_ProduceCompileHintsForArrowFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_ProduceCompileHintsForArrowFunctions_Test_vtable {
        destroy: ScriptTest_ProduceCompileHintsForArrowFunctions_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_ProduceCompileHintsForArrowFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_ProduceCompileHintsForArrowFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_ProduceCompileHintsForArrowFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_ProduceCompileHintsForArrowFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let code: *const i8 = c"lazy1 = () => {}; (() => { lazy2 = () => {} })()".as_ptr();
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        // Test producing compile hints.
        {
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source,
                ScriptCompiler::kProduceCompileHints,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_1,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_3, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                369,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_4,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_4.p(),
                        );
                        let a_5 = t_4.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            374,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_2 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"0u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &0,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_8,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_10, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_8.p());
                            let a_9 = t_8.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_10.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                378,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_10.live(), a_9);
                        }
                    }
                }
            }
            // Call one of the lazy functions and retrieve compile hints again.
            let code2: *const i8 = c"lazy1();".as_ptr();
            let mut script_source2 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    code2,
                ),
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source2 = rt::guard(&raw mut script_source2);
            let script2 = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source2,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result2 = Script::Run(Local::<Script>::op_arrow(&raw const script2), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result2.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_11,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_11.p(),
                        );
                        let a_12 = t_11.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            389,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result2.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_3 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"1u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &1,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_15,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_17, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_15.p());
                            let a_16 = t_15.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_17.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                393,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_17.live(), a_16);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"8".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &8,
                        vector_i32::op_index(compile_hints, 0),
                    );
                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_18,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_20, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_18.p());
                            let a_19 = t_18.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_20.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                394,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_20.live(), a_19);
                        }
                    }
                }
            }
            // Call the other lazy function and retrieve the compile hints again.
            let code3: *const i8 = c"lazy2();".as_ptr();
            let mut script_source3 = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    code3,
                ),
                origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _script_source3 = rt::guard(&raw mut script_source3);
            let script3 = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source3,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result3 = Script::Run(Local::<Script>::op_arrow(&raw const script3), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result3.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_21,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_21.p(),
                        );
                        let a_22 = t_21.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_23.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            405,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_24.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result3.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_24.live()
                            }),
                        );
                        AssertHelper::op_assign(t_23.live(), a_22);
                    }
                }
            }
            {
                rt::local!(compile_hints, vector_i32);
                CompileHintsCollector::GetCompileHints(
                    compile_hints,
                    Local::<CompileHintsCollector>::op_arrow(&Script::GetCompileHintsCollector(
                        Local::<Script>::op_arrow(&raw const script),
                    )),
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                );
                let _compile_hints_4 = rt::guard(compile_hints);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_usize(
                        &raw mut gtest_ar,
                        c"2u".as_ptr(),
                        c"compile_hints.size()".as_ptr(),
                        &2,
                        &vector_i32::size(compile_hints),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_25,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_27, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_25.p());
                            let a_26 = t_25.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_27.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                409,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_27.live(), a_26);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"8".as_ptr(),
                        c"compile_hints[0]".as_ptr(),
                        &8,
                        vector_i32::op_index(compile_hints, 0),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_28,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_30, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_28.p());
                            let a_29 = t_28.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_30.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                410,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_30.live(), a_29);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"35".as_ptr(),
                        c"compile_hints[1]".as_ptr(),
                        &35,
                        vector_i32::op_index(compile_hints, 1),
                    );
                    let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(
                                t_31,
                                crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                            );
                            rt::temp!(t_33, AssertHelper);
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_31.p());
                            let a_32 = t_31.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                            AssertHelper::ctor(
                                t_33.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                411,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_33.live(), a_32);
                        }
                    }
                }
            }
        }
    }
}

pub static ScriptTest_ProduceCompileHintsForArrowFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ScriptTest_ProduceCompileHintsForArrowFunctions_Test_test_info_() {
    *ScriptTest_ProduceCompileHintsForArrowFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8de0);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ProduceCompileHintsForArrowFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                352,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                352,
            ),
            unique_ptr_8de0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_ProduceCompileHintsForArrowFunctions_Test>>(
                    TestFactoryImpl::<ScriptTest_ProduceCompileHintsForArrowFunctions_Test>::internal_new_cfcbb(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_ProduceCompileHintsForArrowFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

pub unsafe fn CompileHintsCallback(position: i32, data: *mut rt::c_void) -> bool {
    let hints = data as *mut vector_i32;
    !__Cr_op_eq_T_T_bc68b::<i32>(
        find___wrap_iter_i32_ptr_i32(vector_i32::begin(hints), vector_i32::end(hints), position),
        vector_i32::end(hints),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_ConsumeCompileHints_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_ConsumeCompileHints_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test),
    pub Setup: unsafe fn(*mut CompileHintsTest_ConsumeCompileHints_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_ConsumeCompileHints_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_ConsumeCompileHints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_ConsumeCompileHints_Test_vtable {
        destroy: CompileHintsTest_ConsumeCompileHints_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_ConsumeCompileHints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_ConsumeCompileHints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_ConsumeCompileHints_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_ConsumeCompileHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut compile_hints = rt::room!(vector_i32);
        CompileHintsTest::ProduceCompileHintsHelper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin_: &[c"function lazy1() {} function lazy2() {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size_: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        {
            let code: *const i8 = c"function func1() {} function func2() {}".as_ptr();
            let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_fn_void_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    code,
                ),
                origin,
                Some(CompileHintsCallback),
                &raw mut compile_hints as *mut rt::c_void,
            );
            let _script_source = rt::guard(&raw mut script_source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source,
                ScriptCompiler::kConsumeCompileHints,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_1,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_1.p(),
                        );
                        let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            447,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        450,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        451,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_ConsumeCompileHints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_ConsumeCompileHints_Test_test_info_() {
    *CompileHintsTest_ConsumeCompileHints_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_dad1_edad1);
            string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ConsumeCompileHints".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_CompileHintsTest(),
                SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                    423,
                ),
                SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                    423,
                ),
                __Cr_unique_ptr_dad1_edad1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompileHintsTest_ConsumeCompileHints_Test>>(
                        TestFactoryImpl::<CompileHintsTest_ConsumeCompileHints_Test>::internal_new_b8ea3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl CompileHintsTest_ConsumeCompileHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_vtable {
        destroy: CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut compile_hints = rt::room!(vector_i32);
        CompileHintsTest::ProduceCompileHintsHelper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin_: &[c"lazy1 = (a, b, c) => {}; lazy2 = () => {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size_: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        {
            let code: *const i8 = c"func1 = (a, b, c) => {}; func2 = () => {}".as_ptr();
            let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_fn_void_ptr(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    code,
                ),
                origin,
                Some(CompileHintsCallback),
                &raw mut compile_hints as *mut rt::c_void,
            );
            let _script_source = rt::guard(&raw mut script_source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut script_source,
                ScriptCompiler::kConsumeCompileHints,
                ScriptCompiler::kNoCacheNoReason,
            ));
            let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_1,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_1.p(),
                        );
                        let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            478,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"result.IsEmpty()".as_ptr(),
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
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        481,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        482,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_test_info_() {
    *CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d0e);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConsumeCompileHintsForArrowFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_8d0e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test,
                >::internal_new_ebf23());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_ConsumeCompileHintsForArrowFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_StreamingCompileHints_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_StreamingCompileHints_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test),
    pub Setup: unsafe fn(*mut CompileHintsTest_StreamingCompileHints_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_StreamingCompileHints_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_StreamingCompileHints_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_StreamingCompileHints_Test_vtable {
        destroy: CompileHintsTest_StreamingCompileHints_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_StreamingCompileHints_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_StreamingCompileHints_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_StreamingCompileHints_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_StreamingCompileHints_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        // Produce compile hints which we'll use as data later. The function positions
        // must match the script we're compiling later, but we'll change the script
        // source code to make sure that 1) the compile result is not coming from a
        // cache 2) we're querying the correct functions.
        let mut compile_hints = rt::room!(vector_i32);
        CompileHintsTest::ProduceCompileHintsHelper(
            &raw mut compile_hints,
            this as *mut CompileHintsTest,
            initializer_list::<*const i8> {
                __begin_: &[c"function lazy1() {} function lazy2() {}".as_ptr(), c"lazy1()".as_ptr()]
                    as *const [*const i8; 2] as *const *const i8,
                __size_: 2,
            },
        );
        let _compile_hints = rt::guard(&raw mut compile_hints);
        // Consume compile hints.
        let mut chunks: [*const i8; 2] = [c"function func1() {} function func2() {}".as_ptr(), std::ptr::null::<i8>()];
        rt::local!(source, ScriptCompiler_StreamedSource);
        ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
            source,
            unique_ptr_ExternalSourceStream::__Cr_new_T_192_5224d::<TestSourceStream>(
                &mut rt::scoped(make_unique_T_712::<TestSourceStream>(TestSourceStream::new(
                    &raw mut chunks as *mut *const i8,
                )))
                .0,
            ),
            ScriptCompiler_StreamedSource::ONE_BYTE,
        );
        let _source = rt::guard(source);
        let mut task = unique_ptr_ScriptStreamingTask::new_165(ScriptCompiler::StartStreaming(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            source,
            script_type::kClassic,
            ScriptCompiler::kConsumeCompileHints,
            Some(CompileHintsCallback),
            &raw mut compile_hints as *mut rt::c_void,
        ));
        let _task = rt::guard(&raw mut task);
        // TestSourceStream::GetMoreData won't block, so it's OK to just join the
        // background task.
        StreamerThread::StartThreadForTaskAndJoin(task.get());
        unique_ptr_ScriptStreamingTask::__Cr_reset_T_3fbf5(
            &raw mut task,
            std::ptr::null_mut::<ScriptCompiler_ScriptStreamingTask>(),
        );
        let mut full_source =
            unique_ptr_i8_array::new_445(TestSourceStream::FullSourceString(&raw mut chunks as *mut *const i8));
        let _full_source = rt::guard(&raw mut full_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile_StreamedSource_ptr(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            source,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                full_source.get(),
            ),
            origin,
        ));
        let result = Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        525,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        527,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        528,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_StreamingCompileHints_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_StreamingCompileHints_Test_test_info_() {
    *CompileHintsTest_StreamingCompileHints_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aac8);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StreamingCompileHints".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                485,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                485,
            ),
            unique_ptr_aac8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompileHintsTest_StreamingCompileHints_Test>>(
                    TestFactoryImpl::<CompileHintsTest_StreamingCompileHints_Test>::internal_new_05790(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_StreamingCompileHints_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentBasic_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentBasic_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test),
    pub Setup:
        unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentBasic_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentBasic_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentBasic_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        552,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        554,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f2".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        555,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f2\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentBasic_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_514f);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                531,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                531,
            ),
            unique_ptr_514f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentBasic_Test>>(
                    TestFactoryImpl::<CompileHintsTest_CompileHintsMagicCommentBasic_Test>::internal_new_fca82(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        580,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        581,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"C.prototype.f2".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        582,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"C.prototype.f2\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        584,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled( \"Object.getOwnPropertyDescriptor(C.prototype, 'f3').set\")"
                                    .as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"Object.getOwnPropertyDescriptor(o, 'f4').get".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_17,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_17.p(),
                    );
                    let a_18 = t_17.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"Object.getOwnPropertyDescriptor(o, 'f4').get\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_214d);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentDifferentFunctionTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                558,
            ),
            unique_ptr_214d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test,
                >::internal_new_89892());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentDifferentFunctionTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        610,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        612,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        // Compile hint between functions is not picked up.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        614,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f2\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b15d);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentBetweenFunctions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                589,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                589,
            ),
            unique_ptr_b15d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test,
                >::internal_new_8e221());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentBetweenFunctions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentInvalid_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentInvalid_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsMagicCommentInvalid_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentInvalid_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentInvalid_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentInvalid_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentInvalid_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentInvalid_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentInvalid_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentInvalid_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentInvalid_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        639,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
        // Retrieve the function object for f1.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        642,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentInvalid_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentInvalid_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentInvalid_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5753);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentInvalid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                617,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                617,
            ),
            unique_ptr_5753::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentInvalid_Test>>(
                    TestFactoryImpl::<CompileHintsTest_CompileHintsMagicCommentInvalid_Test>::internal_new_a88da(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentInvalid_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

/// Regression test for https://issues.chromium.org/issues/351876778 , repurposed
/// for the per-function version, since the per-file version no longer has the
/// "value" field which could be two byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_CompileHintsMagicCommentInvalid2_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_CompileHintsMagicCommentInvalid2_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test),
    pub delete: unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_CompileHintsMagicCommentInvalid2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_CompileHintsMagicCommentInvalid2_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_CompileHintsMagicCommentInvalid2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_CompileHintsMagicCommentInvalid2_Test_vtable {
        destroy: ScriptTest_CompileHintsMagicCommentInvalid2_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_CompileHintsMagicCommentInvalid2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_CompileHintsMagicCommentInvalid2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_CompileHintsMagicCommentInvalid2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_CompileHintsMagicCommentInvalid2_Test_VTABLE.0.0.slots as *const rt::Table;
        // Regression test for https://issues.chromium.org/issues/351876778 , repurposed
        // for the per-function version, since the per-file version no longer has the
        // "value" field which could be two byte.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        668,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
    }
}

pub static ScriptTest_CompileHintsMagicCommentInvalid2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_CompileHintsMagicCommentInvalid2_Test_test_info_() {
    *ScriptTest_CompileHintsMagicCommentInvalid2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_609c);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentInvalid2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                648,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                648,
            ),
            unique_ptr_609c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_CompileHintsMagicCommentInvalid2_Test>>(
                    TestFactoryImpl::<ScriptTest_CompileHintsMagicCommentInvalid2_Test>::internal_new_6e522(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_CompileHintsMagicCommentInvalid2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        // Not enabling the magic comment with compile options!
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        689,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        691,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7dd3_57dd3);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentNotEnabledByCompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                671,
            ),
            __Cr_unique_ptr_7dd3_57dd3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test,
                >::internal_new_ccaf5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentNotEnabledByCompileOptions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_StreamingCompileHintsMagic_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_StreamingCompileHintsMagic_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test),
    pub Setup:
        unsafe fn(*mut CompileHintsTest_StreamingCompileHintsMagic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_StreamingCompileHintsMagic_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_StreamingCompileHintsMagic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_StreamingCompileHintsMagic_Test_vtable {
        destroy: CompileHintsTest_StreamingCompileHintsMagic_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_StreamingCompileHintsMagic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_StreamingCompileHintsMagic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_StreamingCompileHintsMagic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_StreamingCompileHintsMagic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        // Consume compile hints.
        let mut chunks: [*const i8; 5] = [
            c"//# allFunctionsCalled".as_ptr(),
            c"OnLoad\n".as_ptr(),
            c"function func1() {} function fu".as_ptr(),
            c"nc2() {}".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        rt::local!(source, ScriptCompiler_StreamedSource);
        ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
            source,
            unique_ptr_ExternalSourceStream::__Cr_new_T_192_5224d::<TestSourceStream>(
                &mut rt::scoped(make_unique_T_712::<TestSourceStream>(TestSourceStream::new(
                    &raw mut chunks as *mut *const i8,
                )))
                .0,
            ),
            ScriptCompiler_StreamedSource::ONE_BYTE,
        );
        let _source = rt::guard(source);
        let mut task = unique_ptr_ScriptStreamingTask::new_165(ScriptCompiler::StartStreaming(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            source,
            script_type::kClassic,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            None,
            std::ptr::null_mut::<rt::c_void>(),
        ));
        let _task = rt::guard(&raw mut task);
        // TestSourceStream::GetMoreData won't block, so it's OK to just join the
        // background task.
        StreamerThread::StartThreadForTaskAndJoin(task.get());
        unique_ptr_ScriptStreamingTask::__Cr_reset_T_3fbf5(
            &raw mut task,
            std::ptr::null_mut::<ScriptCompiler_ScriptStreamingTask>(),
        );
        let mut full_source =
            unique_ptr_i8_array::new_445(TestSourceStream::FullSourceString(&raw mut chunks as *mut *const i8));
        let _full_source = rt::guard(&raw mut full_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile_StreamedSource_ptr(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            source,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                full_source.get(),
            ),
            origin,
        ));
        let result = Script::Run(
            Local::<Script>::op_arrow(&raw const script),
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        727,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        729,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"func2".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        730,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"func2\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CompileHintsTest_StreamingCompileHintsMagic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_StreamingCompileHintsMagic_Test_test_info_() {
    *CompileHintsTest_StreamingCompileHintsMagic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b159);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StreamingCompileHintsMagic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                694,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                694,
            ),
            unique_ptr_b159::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CompileHintsTest_StreamingCompileHintsMagic_Test>>(
                    TestFactoryImpl::<CompileHintsTest_StreamingCompileHintsMagic_Test>::internal_new_c3555(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_StreamingCompileHintsMagic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentAfterComments_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsMagicCommentAfterComments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_vtable {
        destroy: CompileHintsTest_CompileHintsMagicCommentAfterComments_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsMagicCommentAfterComments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsMagicCommentAfterComments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsMagicCommentAfterComments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kProduceCompileHints | ScriptCompiler::kFollowCompileHintsMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        757,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"f1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        759,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"f1\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_test_info_() {
    *CompileHintsTest_CompileHintsMagicCommentAfterComments_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ae9);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsMagicCommentAfterComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                733,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                733,
            ),
            unique_ptr_7ae9::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsMagicCommentAfterComments_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsMagicCommentAfterComments_Test,
                >::internal_new_34ca9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsMagicCommentAfterComments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicComment_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsPerFunctionMagicComment_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_vtable {
        destroy: CompileHintsTest_CompileHintsPerFunctionMagicComment_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsPerFunctionMagicComment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsPerFunctionMagicComment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsPerFunctionMagicComment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kFollowCompileHintsPerFunctionMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        786,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        788,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_2".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        789,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_test_info_() {
    *CompileHintsTest_CompileHintsPerFunctionMagicComment_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa80);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsPerFunctionMagicComment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                762,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                762,
            ),
            unique_ptr_aa80::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsPerFunctionMagicComment_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsPerFunctionMagicComment_Test,
                >::internal_new_dd894());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsPerFunctionMagicComment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_vtable {
        destroy: CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kFollowCompileHintsPerFunctionMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        819,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_3".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        821,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_3\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_5".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        822,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_5\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_1".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        824,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_17,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_17.p(),
                    );
                    let a_18 = t_17.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        825,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_4".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_21,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_21.p(),
                    );
                    let a_22 = t_21.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        826,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_4\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_6".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_25,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_25.p(),
                    );
                    let a_26 = t_25.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        827,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_6\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_7".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_29,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_29.p(),
                    );
                    let a_30 = t_29.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_7\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_test_info_() {
    *CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fd91);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsPerFunctionMagicCommentSome".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_fd91::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test,
                >::internal_new_7ba79());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentSome_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_vtable {
        destroy: CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kFollowCompileHintsPerFunctionMagicComment,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        860,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_1".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        862,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_2".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        863,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_3".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        864,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_3\")".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_4".as_ptr(),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_17,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_17.p(),
                    );
                    let a_18 = t_17.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_4\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
    }
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_test_info_() {
    *CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c8f6_7c8f6);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsPerFunctionMagicCommentContinued".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                831,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                831,
            ),
            __Cr_unique_ptr_c8f6_7c8f6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test>,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test,
                >::internal_new_eaec3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentContinued_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test {
    pub base: CompileHintsTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_vtable {
    pub destroy: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test),
    pub delete: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test),
    pub SetUp: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test),
    pub TearDown: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test),
    pub TestBody: unsafe fn(*mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test),
    pub Setup: unsafe fn(
        *mut CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_VTABLE: rt::Const<(
    rt::VTable<CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_vtable {
        destroy: CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test::dtor,
        delete: |p0| unsafe {
            CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompileHintsTest::ctor(this as *mut CompileHintsTest);
        *(this as *mut *const rt::Table) =
            &raw const CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let url: *const i8 = c"http://www.foo.com/foo.js".as_ptr();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    url,
                ),
            ),
            13,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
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
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                code,
            ),
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let result = Script::Run(Local::<Script>::op_arrow(&raw const script), context);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(result.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        892,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.IsEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_1".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        894,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_1\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(CompileHintsTest::FunctionIsCompiled(
                    this as *mut CompileHintsTest,
                    c"test_function_2".as_ptr(),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_9,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_9.p(),
                    );
                    let a_10 = t_9.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                            __size_: 46,
                            _of: std::marker::PhantomData,
                        },
                        895,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"FunctionIsCompiled(\"test_function_2\")".as_ptr(),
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
    }
}

pub static CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_test_info_() {
    *CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3053_33053);
        string::ctor_0(t_1.p(), c"CompileHintsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_CompileHintsTest(),
            SuiteApiResolver::<CompileHintsTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                869,
            ),
            SuiteApiResolver::<CompileHintsTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                869,
            ),
            __Cr_unique_ptr_3053_33053::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test,
                    >,
                >(TestFactoryImpl::<
                    CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test,
                >::internal_new_eeb26());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CompileHintsTest_CompileHintsPerFunctionMagicCommentNotEnabledByCompileOptions_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CompileHintsTest::dtor(this as *mut CompileHintsTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HistogramRecorder {
    pub _empty: u8,
}

impl HistogramRecorder {
    #[inline]
    pub unsafe fn Reset() {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HistogramRecorder_mutex_.p()));
        map_string_unique_ptr_vector_i32::__Cr_clear_6cead(HistogramRecorder_histograms_.p());
    }

    #[inline]
    pub unsafe fn CreateHistogram(name: *const i8, min: i32, max: i32, buckets: usize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HistogramRecorder_mutex_.p()));
        let entry: *mut unique_ptr_vector_i32 = {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            map_string_unique_ptr_vector_i32::__Cr_op_index_string_ref_ac09b(
                HistogramRecorder_histograms_.p(),
                t_1.live(),
            )
        };
        if !(*entry).to_bool() {
            unique_ptr_vector_i32::op_assign_unique_ptr_vector_i32_ref(
                entry,
                &mut rt::scoped(make_unique_T_712::<vector_i32>(vector_i32::new())).0,
            );
        }
        (*entry).get() as *mut rt::c_void
    }

    #[inline]
    pub unsafe fn AddHistogramSample(histogram: *mut rt::c_void, sample: i32) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HistogramRecorder_mutex_.p()));
        vector_i32::__Cr_push_back_T_7444b(histogram as *mut vector_i32, sample);
    }

    #[inline]
    pub unsafe fn Count(name: *const i8) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(HistogramRecorder_mutex_.p()));
        let it = map_string_unique_ptr_vector_i32::find_i8_ptr_ref(HistogramRecorder_histograms_.p(), &raw const name);
        if __Cr_op_eq_T_T_414b9::<string, unique_ptr_vector_i32, __tree_node_f348>(
            it,
            map_string_unique_ptr_vector_i32::end::<__tree_node_f348>(HistogramRecorder_histograms_.p()),
        ) || !(*__map_iterator::<__tree_iterator_5040>::__Cr_op_arrow_const_f7497(&raw const it)).second.to_bool()
        {
            return 0;
        }
        vector_i32::size(
            (*__map_iterator::<__tree_iterator_5040>::__Cr_op_arrow_const_f7497(&raw const it)).second.op_arrow(),
        )
    }
}

pub static HistogramRecorder_mutex_: rt::Global<Mutex> = rt::Global::zeroed();

pub unsafe fn start_HistogramRecorder_mutex_() {
    Mutex::ctor(HistogramRecorder_mutex_.p());
    rt::at_exit!(HistogramRecorder_mutex_.p());
}

pub static HistogramRecorder_histograms_: rt::Global<map_string_unique_ptr_vector_i32> = rt::Global::zeroed();

pub unsafe fn start_HistogramRecorder_histograms_() {
    map_string_unique_ptr_vector_i32::ctor(HistogramRecorder_histograms_.p());
    rt::at_exit!(HistogramRecorder_histograms_.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeThread {
    pub base: Thread,
    pub task_: unique_ptr_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeThread_vtable {
    pub destroy: unsafe fn(*mut OffThreadDeserializeThread),
    pub delete: unsafe fn(*mut OffThreadDeserializeThread),
    pub Run: unsafe fn(*mut OffThreadDeserializeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut OffThreadDeserializeThread),
    pub Dispatch: unsafe fn(*mut OffThreadDeserializeThread),
}

impl rt::Destroy for OffThreadDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut OffThreadDeserializeThread) { OffThreadDeserializeThread::dtor(this) }
}

pub static OffThreadDeserializeThread_VTABLE: rt::Const<(rt::VTable<OffThreadDeserializeThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OffThreadDeserializeThread_vtable {
            destroy: OffThreadDeserializeThread::dtor,
            delete: |p0| unsafe {
                OffThreadDeserializeThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: OffThreadDeserializeThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl OffThreadDeserializeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const OffThreadDeserializeThread_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(&raw mut (*this).task_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ConsumeCodeCacheTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"OffThreadDeserializeThread".as_ptr(), 0));
        (*this).base.vptr = &raw const OffThreadDeserializeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = unique_ptr_ConsumeCodeCacheTask::new_165(task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ConsumeCodeCacheTask::Run((*this).task_.op_arrow()); }

    #[inline]
    pub unsafe fn TakeTask(this: *mut Self) -> unique_ptr_ConsumeCodeCacheTask {
        unique_ptr_ConsumeCodeCacheTask::new(&raw mut (*this).task_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_CompileAndDeserializeHistograms_Test {
    pub base: ScriptTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScriptTest_CompileAndDeserializeHistograms_Test_vtable {
    pub destroy: unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test),
    pub delete: unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test),
    pub SetUp: unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test),
    pub TearDown: unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test),
    pub TestBody: unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test),
    pub Setup:
        unsafe fn(*mut ScriptTest_CompileAndDeserializeHistograms_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScriptTest_CompileAndDeserializeHistograms_Test_VTABLE: rt::Const<(
    rt::VTable<ScriptTest_CompileAndDeserializeHistograms_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScriptTest_CompileAndDeserializeHistograms_Test_vtable {
        destroy: ScriptTest_CompileAndDeserializeHistograms_Test::dtor,
        delete: |p0| unsafe {
            ScriptTest_CompileAndDeserializeHistograms_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ScriptTest_CompileAndDeserializeHistograms_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScriptTest_CompileAndDeserializeHistograms_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScriptTest::ctor(this as *mut ScriptTest);
        *(this as *mut *const rt::Table) =
            &raw const ScriptTest_CompileAndDeserializeHistograms_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        HistogramRecorder::Reset();
        Isolate::SetCreateHistogramFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(HistogramRecorder::CreateHistogram),
        );
        Isolate::SetAddHistogramSampleFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(HistogramRecorder::AddHistogramSample),
        );
        rt::local!(classic_origin, ScriptOrigin);
        ScriptOrigin::ctor(
            classic_origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"classic.js".as_ptr(),
                ),
            ),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        rt::local!(module_origin, ScriptOrigin);
        ScriptOrigin::ctor(
            module_origin,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"module.mjs".as_ptr(),
                ),
            ),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            true,
            Local::<Data>::new(),
        );
        // 1. Main-thread classic script compile.
        let classic_code: *const i8 = c"function classic_fn() { return 1; }".as_ptr();
        let mut classic_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                classic_code,
            ),
            classic_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _classic_source = rt::guard(&raw mut classic_source);
        let classic_script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                WithDefaultPlatformMixin<Test>,
            >(this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>),
            &raw mut classic_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let mut classic_cache = unique_ptr_CachedData::new_165(ScriptCompiler::CreateCodeCache(
            Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const classic_script)),
        ));
        let _classic_cache = rt::guard(&raw mut classic_cache);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_1,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_3, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_1.p(),
                    );
                    let a_2 = t_1.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        975,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_4,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_6, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_4.p(),
                    );
                    let a_5 = t_4.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        977,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_7,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_7.p(),
                    );
                    let a_8 = t_7.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        979,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_10,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_10.p(),
                    );
                    let a_11 = t_10.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        981,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        983,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_16,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_18, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_16.p(),
                    );
                    let a_17 = t_16.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        985,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // 2. Main-thread module script compile.
        let module_code: *const i8 = c"export function module_fn() { return 2; }".as_ptr();
        let mut module_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                module_code,
            ),
            module_origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _module_source = rt::guard(&raw mut module_source);
        let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut module_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let mut module_cache =
            unique_ptr_CachedData::new_165(ScriptCompiler::CreateCodeCache_Local_UnboundModuleScript(
                Module::GetUnboundModuleScript(Local::<Module>::op_arrow(&raw const module)),
            ));
        let _module_cache = rt::guard(&raw mut module_cache);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_19,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_21, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_19.p(),
                    );
                    let a_20 = t_19.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        997,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_22,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_24, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_22.p(),
                    );
                    let a_23 = t_22.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        999,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_25,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_27, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_25.p(),
                    );
                    let a_26 = t_25.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1001,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_28,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_30, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_28.p(),
                    );
                    let a_29 = t_28.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1003,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_31,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_33, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_31.p(),
                    );
                    let a_32 = t_31.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1005,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.MainThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_34,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_36, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_34.p(),
                    );
                    let a_35 = t_34.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1007,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        // 3. Main-thread classic script deserialize.
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let cached_data =
                rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(
                cached_data,
                (*classic_cache.op_arrow()).data,
                (*classic_cache.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let mut cached_classic_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    classic_code,
                ),
                classic_origin,
                cached_data,
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _cached_classic_source = rt::guard(&raw mut cached_classic_source);
            MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut cached_classic_source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*ScriptCompiler_Source::GetCachedData(&raw const cached_classic_source)).rejected,
                    ),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_38,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_41, string);
                        rt::temp!(t_40, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_38.p(),
                        );
                        let a_39 = t_38.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_40.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            1020,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_41.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cached_classic_source.GetCachedData()->rejected".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_41.live()
                            }),
                        );
                        AssertHelper::op_assign(t_40.live(), a_39);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_42,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_44, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_42.p(),
                    );
                    let a_43 = t_42.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1023,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_45,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_47, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_45.p(),
                    );
                    let a_46 = t_45.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1025,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_48,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_50, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_48.p(),
                    );
                    let a_49 = t_48.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1027,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_51,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_53, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_51.p(),
                    );
                    let a_52 = t_51.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1029,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_54,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_56, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_54.p(),
                    );
                    let a_55 = t_54.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1031,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_57,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_59, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_57.p(),
                    );
                    let a_58 = t_57.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1033,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &3,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_60,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_62, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_60.p(),
                    );
                    let a_61 = t_60.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1034,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_63,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_65, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_63.p(),
                    );
                    let a_64 = t_63.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1036,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_66,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_68, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_66.p(),
                    );
                    let a_67 = t_66.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1038,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_69,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_71, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_69.p(),
                    );
                    let a_70 = t_69.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1040,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        // 4. Main-thread module script deserialize.
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            let cached_data =
                rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(
                cached_data,
                (*module_cache.op_arrow()).data,
                (*module_cache.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let mut cached_module_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    module_code,
                ),
                module_origin,
                cached_data,
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _cached_module_source = rt::guard(&raw mut cached_module_source);
            MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut cached_module_source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*ScriptCompiler_Source::GetCachedData(&raw const cached_module_source)).rejected,
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_73,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_76, string);
                        rt::temp!(t_75, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_73.p(),
                        );
                        let a_74 = t_73.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_75.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            1053,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_76.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"cached_module_source.GetCachedData()->rejected".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_76.live()
                            }),
                        );
                        AssertHelper::op_assign(t_75.live(), a_74);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_77,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_79, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_77.p(),
                    );
                    let a_78 = t_77.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1056,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_80,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_82, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_80.p(),
                    );
                    let a_81 = t_80.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1058,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_83,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_85, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_83.p(),
                    );
                    let a_84 = t_83.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1060,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_86,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_88, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_86.p(),
                    );
                    let a_87 = t_86.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1062,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread.Classic".as_ptr()),
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_89,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_91, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_89.p(),
                    );
                    let a_90 = t_89.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1064,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread.Module".as_ptr()),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_92,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_94, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_92.p(),
                    );
                    let a_93 = t_92.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1066,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &4,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_95,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_97, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_95.p(),
                    );
                    let a_96 = t_95.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_97.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1067,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_97.live(), a_96);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_98,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_100, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_98.p(),
                    );
                    let a_99 = t_98.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1069,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_101,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_103, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_101.p(),
                    );
                    let a_102 = t_101.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1071,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_104,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_106, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_104.p(),
                    );
                    let a_105 = t_104.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1073,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        // 5. Background streaming classic script compile.
        {
            let mut chunks: [*const i8; 2] =
                [c"function streamed_classic() { return 3; }".as_ptr(), std::ptr::null::<i8>()];
            rt::local!(streamed_source, ScriptCompiler_StreamedSource);
            ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
                streamed_source,
                unique_ptr_ExternalSourceStream::__Cr_new_T_192_5224d::<TestSourceStream>(
                    &mut rt::scoped(make_unique_T_712::<TestSourceStream>(TestSourceStream::new(
                        &raw mut chunks as *mut *const i8,
                    )))
                    .0,
                ),
                ScriptCompiler_StreamedSource::ONE_BYTE,
            );
            let _streamed_source = rt::guard(streamed_source);
            let mut task = unique_ptr_ScriptStreamingTask::new_165(ScriptCompiler::StartStreaming(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                streamed_source,
                script_type::kClassic,
                ScriptCompiler::kNoCompileOptions,
                None,
                std::ptr::null_mut::<rt::c_void>(),
            ));
            let _task = rt::guard(&raw mut task);
            StreamerThread::StartThreadForTaskAndJoin(task.get());
            unique_ptr_ScriptStreamingTask::__Cr_reset_T_3fbf5(
                &raw mut task,
                std::ptr::null_mut::<ScriptCompiler_ScriptStreamingTask>(),
            );
            let mut full_source =
                unique_ptr_i8_array::new_445(TestSourceStream::FullSourceString(&raw mut chunks as *mut *const i8));
            let _full_source = rt::guard(&raw mut full_source);
            MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile_StreamedSource_ptr(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                streamed_source,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    full_source.get(),
                ),
                classic_origin,
            ));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr()),
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_107,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_109, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_107.p(),
                    );
                    let a_108 = t_107.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1096,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr()),
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_110,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_112, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_110.p(),
                    );
                    let a_111 = t_110.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1098,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")".as_ptr(),
                &0,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr()),
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_113,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_115, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_113.p(),
                    );
                    let a_114 = t_113.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &5,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_116,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_118, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_116.p(),
                    );
                    let a_117 = t_116.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &3,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_119,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_121, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_119.p(),
                    );
                    let a_120 = t_119.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_121.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_121.live(), a_120);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_122,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_124, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_122.p(),
                    );
                    let a_123 = t_122.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_124.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_125,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_127, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_125.p(),
                    );
                    let a_126 = t_125.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        // 6. Background streaming module script compile.
        {
            let mut chunks: [*const i8; 2] =
                [c"export function streamed_module() { return 4; }".as_ptr(), std::ptr::null::<i8>()];
            rt::local!(streamed_source, ScriptCompiler_StreamedSource);
            ScriptCompiler_StreamedSource::ctor_unique_ptr_ExternalSourceStream(
                streamed_source,
                unique_ptr_ExternalSourceStream::__Cr_new_T_192_5224d::<TestSourceStream>(
                    &mut rt::scoped(make_unique_T_712::<TestSourceStream>(TestSourceStream::new(
                        &raw mut chunks as *mut *const i8,
                    )))
                    .0,
                ),
                ScriptCompiler_StreamedSource::ONE_BYTE,
            );
            let _streamed_source_2 = rt::guard(streamed_source);
            let mut task = unique_ptr_ScriptStreamingTask::new_165(ScriptCompiler::StartStreaming(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                streamed_source,
                script_type::kModule,
                ScriptCompiler::kNoCompileOptions,
                None,
                std::ptr::null_mut::<rt::c_void>(),
            ));
            let _task_2 = rt::guard(&raw mut task);
            StreamerThread::StartThreadForTaskAndJoin(task.get());
            unique_ptr_ScriptStreamingTask::__Cr_reset_T_3fbf5(
                &raw mut task,
                std::ptr::null_mut::<ScriptCompiler_ScriptStreamingTask>(),
            );
            let mut full_source =
                unique_ptr_i8_array::new_445(TestSourceStream::FullSourceString(&raw mut chunks as *mut *const i8));
            let _full_source_2 = rt::guard(&raw mut full_source);
            MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule_Local_Context(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                streamed_source,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    full_source.get(),
                ),
                module_origin,
            ));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread".as_ptr()),
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_128,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_130, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_128.p(),
                    );
                    let a_129 = t_128.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_130.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_130.live(), a_129);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Classic\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Classic".as_ptr()),
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_131,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_133, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_131.p(),
                    );
                    let a_132 = t_131.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_133.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_133.live(), a_132);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.BackgroundThread.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.BackgroundThread.Module".as_ptr()),
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_134,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_136, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_134.p(),
                    );
                    let a_135 = t_134.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_136.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_136.live(), a_135);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds\")".as_ptr(),
                &6,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds".as_ptr()),
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_137,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_139, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_137.p(),
                    );
                    let a_138 = t_137.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_139.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1136,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_139.live(), a_138);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Classic\")".as_ptr(),
                &3,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_140,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_142, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_140.p(),
                    );
                    let a_141 = t_140.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_142.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_142.live(), a_141);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.Module\")".as_ptr(),
                &3,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_143,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_145, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_143.p(),
                    );
                    let a_144 = t_143.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_145.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_145.live(), a_144);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_146,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_148, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_146.p(),
                    );
                    let a_147 = t_146.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_148.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_148.live(), a_147);
                }
            }
        }
        // 7. Background classic script deserialize.
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(deserialize_thread, OffThreadDeserializeThread);
            OffThreadDeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    make_unique_CachedData_0(
                        (*classic_cache.op_arrow()).data,
                        (*classic_cache.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let cached_data =
                rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(
                cached_data,
                (*classic_cache.op_arrow()).data,
                (*classic_cache.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    classic_code,
                ),
                classic_origin,
                cached_data,
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(OffThreadDeserializeThread::TakeTask(deserialize_thread)).0,
                ),
            );
            let _source = rt::guard(&raw mut source);
            MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_context::<
                    WithDefaultPlatformMixin<Test>,
                >(
                    this as *const WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_150,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_153, string);
                        rt::temp!(t_152, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_150.p(),
                        );
                        let a_151 = t_150.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_152.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            1164,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_153.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"source.GetCachedData()->rejected".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_153.live()
                            }),
                        );
                        AssertHelper::op_assign(t_152.live(), a_151);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr()),
            );
            let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_154,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_156, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_154.p(),
                    );
                    let a_155 = t_154.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"1u".as_ptr(), c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")".as_ptr(), &1, &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr()));
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_157,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_159, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_157.p(),
                    );
                    let a_158 = t_157.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")"
                    .as_ptr(),
                &0,
                &HistogramRecorder::Count(
                    c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
                ),
            );
            let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_160,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_162, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_160.p(),
                    );
                    let a_161 = t_160.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_162.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_162.live(), a_161);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &3,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_163,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_165, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_163.p(),
                    );
                    let a_164 = t_163.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_165.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_165.live(), a_164);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_166,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_168, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_166.p(),
                    );
                    let a_167 = t_166.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &1,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_169,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_171, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_169.p(),
                    );
                    let a_170 = t_169.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_172,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_174, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_172.p(),
                    );
                    let a_173 = t_172.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_174.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_174.live(), a_173);
                }
            }
        }
        // 8. Background module script deserialize.
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(WithIsolateScopeMixin::<
            WithIsolateMixin_TestWithPlatform,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        {
            rt::local!(deserialize_thread, OffThreadDeserializeThread);
            OffThreadDeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    make_unique_CachedData_0(
                        (*module_cache.op_arrow()).data,
                        (*module_cache.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread_2 = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let cached_data =
                rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
            ScriptCompiler_CachedData::ctor(
                cached_data,
                (*module_cache.op_arrow()).data,
                (*module_cache.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    module_code,
                ),
                module_origin,
                cached_data,
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(OffThreadDeserializeThread::TakeTask(deserialize_thread)).0,
                ),
            );
            let _source_2 = rt::guard(&raw mut source);
            MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                    ),
                    expected_result: false,
                };
                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(
                            t_176,
                            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                        );
                        rt::temp!(t_179, string);
                        rt::temp!(t_178, AssertHelper);
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                            t_176.p(),
                        );
                        let a_177 = t_176.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                        AssertHelper::ctor_string_view(
                            t_178.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                                __size_: 46,
                                _of: std::marker::PhantomData,
                            },
                            1205,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_179.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"source.GetCachedData()->rejected".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_179.live()
                            }),
                        );
                        AssertHelper::op_assign(t_178.live(), a_177);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread".as_ptr()),
            );
            let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_180,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_182, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_180.p(),
                    );
                    let a_181 = t_180.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_182.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_182.live(), a_181);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"1u".as_ptr(), c"HistogramRecorder::Count(\"V8.CompileScriptMicroSeconds.\" \"ConsumeCache.BackgroundThread.Classic\")".as_ptr(), &1, &HistogramRecorder::Count(c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Classic".as_ptr()));
            let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_183,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_185, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_183.p(),
                    );
                    let a_184 = t_183.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_185.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_185.live(), a_184);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module\")"
                    .as_ptr(),
                &1,
                &HistogramRecorder::Count(
                    c"V8.CompileScriptMicroSeconds.ConsumeCache.BackgroundThread.Module".as_ptr(),
                ),
            );
            let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_186,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_188, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_186.p(),
                    );
                    let a_187 = t_186.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_188.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_188.live(), a_187);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds\")".as_ptr(),
                &4,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds".as_ptr()),
            );
            let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_189,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_191, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_189.p(),
                    );
                    let a_190 = t_189.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_191.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_191.live(), a_190);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.Classic\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Classic".as_ptr()),
            );
            let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_192,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_194, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_192.p(),
                    );
                    let a_193 = t_192.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_194.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_194.live(), a_193);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count(\"V8.CompileDeserializeMicroSeconds.Module\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.Module".as_ptr()),
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_195,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_197, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_195.p(),
                    );
                    let a_196 = t_195.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_197.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_197.live(), a_196);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"HistogramRecorder::Count( \"V8.CompileDeserializeMicroSeconds.MainThread\")".as_ptr(),
                &2,
                &HistogramRecorder::Count(c"V8.CompileDeserializeMicroSeconds.MainThread".as_ptr()),
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_198,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_200, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_198.p(),
                    );
                    let a_199 = t_198.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_200.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                        1224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_200.live(), a_199);
                }
            }
        }
        Isolate::SetCreateHistogramFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
        );
        Isolate::SetAddHistogramSampleFunction(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            None,
        );
        HistogramRecorder::Reset();
    }
}

pub static ScriptTest_CompileAndDeserializeHistograms_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScriptTest_CompileAndDeserializeHistograms_Test_test_info_() {
    *ScriptTest_CompileAndDeserializeHistograms_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_f5aa_37bf59f97065f5aa);
        string::ctor_0(t_1.p(), c"ScriptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompileAndDeserializeHistograms".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ScriptTest(),
            SuiteApiResolver::<ScriptTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<ScriptTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/v8-script-unittest.cc".as_ptr(),
                955,
            ),
            __Cr_unique_ptr_f5aa_37bf59f97065f5aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScriptTest_CompileAndDeserializeHistograms_Test>>(
                    TestFactoryImpl::<ScriptTest_CompileAndDeserializeHistograms_Test>::internal_new_4a64d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScriptTest_CompileAndDeserializeHistograms_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScriptTest::dtor(this as *mut ScriptTest); }
}
