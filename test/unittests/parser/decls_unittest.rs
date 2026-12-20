// Copyright 2007-2008 the V8 project authors. All rights reserved.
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
// From test/unittests/parser/decls-unittest.cc

use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, nothing_bool};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate, Signature,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrDeclsTestAbsentInPrototypeTest, UniquePtrDeclsTestAbsentTest, UniquePtrDeclsTestAppearingTest,
    UniquePtrDeclsTestCrossScriptAssignmentToConstTest, UniquePtrDeclsTestCrossScriptConflictsTest,
    UniquePtrDeclsTestCrossScriptDynamicLookupTest, UniquePtrDeclsTestCrossScriptGlobalTest,
    UniquePtrDeclsTestCrossScriptLoadICsTest, UniquePtrDeclsTestCrossScriptReferencesHarmonyRegressTest,
    UniquePtrDeclsTestCrossScriptReferencesHarmonyTest, UniquePtrDeclsTestCrossScriptReferencesSimple2Test,
    UniquePtrDeclsTestCrossScriptReferencesSimpleTest, UniquePtrDeclsTestCrossScriptReferencesTest,
    UniquePtrDeclsTestCrossScriptStaticLookupUndeclaredTest, UniquePtrDeclsTestCrossScriptStoreICsTest,
    UniquePtrDeclsTestExistsInPrototypeTest, UniquePtrDeclsTestGlobalLexicalOSRTest,
    UniquePtrDeclsTestRegress3941ReadsTest, UniquePtrDeclsTestRegress3941Test, UniquePtrDeclsTestRegress425510Test,
    UniquePtrDeclsTestTestAwaitUsingTest, UniquePtrDeclsTestTestUsingTest, UniquePtrDeclsTestUnknownTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, check_eq};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::heap::heap_utils::{invoke_memory_reducing_major_gcs, invoke_minor_gc};
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Expectations {
    EXPECT_RESULT,
    EXPECT_EXCEPTION,
    EXPECT_ERROR,
}

/// A DeclarationContext holds a reference to a v8::Context and keeps
/// track of various declaration related counters to make it easier to
/// track if global declarations in the presence of interceptors behave
/// the right way.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationContext {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub is_initialized: bool,
    pub context: Persistent<Context>,
    pub get_count: i32,
    pub set_count: i32,
    pub query_count: i32,
}

impl DeclarationContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const DECLARATION_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        if (*this).is_initialized {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
            Context::exit(Local::<Context>::arrow(&raw const context));
            PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        }
        Persistent::<Context>::destroy(&raw mut (*this).context);
    }

    #[inline]
    pub unsafe fn get_count(this: *const Self) -> i32 { (*this).get_count }

    #[inline]
    pub unsafe fn set_count(this: *const Self) -> i32 { (*this).set_count }

    #[inline]
    pub unsafe fn query_count(this: *const Self) -> i32 { (*this).query_count }

    /// Perform optional initialization steps on the context after it has
    /// been created. Defaults to none but may be overwritten.
    #[inline]
    pub unsafe fn post_initialize_context(this: *mut Self, context: Local<Context>) {}

    /// Get the holder for the interceptor. Default to the instance template
    /// but may be overwritten.
    #[inline]
    pub unsafe fn get_holder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const function))
    }

    pub unsafe fn handle_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::handle_get(rt::same_bytes(p0), p1) as u32
    }

    pub unsafe fn handle_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::handle_set(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
    }

    pub unsafe fn handle_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::handle_query(rt::same_bytes(p0), p1) as u32
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationContextVtable {
    pub destroy: unsafe fn(*mut DeclarationContext),
    pub delete: unsafe fn(*mut DeclarationContext),
    pub get: unsafe fn(*mut DeclarationContext, usize) -> Local<Value>,
    pub set: unsafe fn(*mut DeclarationContext, usize, usize) -> Maybe<bool>,
    pub query: unsafe fn(*mut DeclarationContext, usize) -> Local<Integer>,
    pub post_initialize_context: unsafe fn(*mut DeclarationContext, usize),
    pub get_holder: unsafe fn(*mut DeclarationContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for DeclarationContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeclarationContext) { DeclarationContext::destroy(this) }
}

pub static DECLARATION_CONTEXT_VTABLE: rt::Const<(rt::VTable<DeclarationContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclarationContextVtable {
            destroy: DeclarationContext::destroy,
            delete: |p0| unsafe {
                DeclarationContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get: |p0, p1| unsafe { DeclarationContext::get(p0, rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe { DeclarationContext::set(p0, rt::same_bytes(p1), rt::same_bytes(p2)) },
            query: |p0, p1| unsafe { DeclarationContext::query(p0, rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                DeclarationContext::post_initialize_context(p0, rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { DeclarationContext::get_holder(p0, rt::same_bytes(p1)) },
        },
    },));

impl DeclarationContext {
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const DECLARATION_CONTEXT_VTABLE.0.0.slots as *const rt::Table,
            isolate: Isolate::get_current(),
            is_initialized: false,
            context: Persistent::<Context>::new(),
            get_count: 0,
            set_count: 0,
            query_count: 0,
        }
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const DECLARATION_CONTEXT_TAG: u16 = 27;

impl DeclarationContext {
    pub unsafe fn initialize_if_needed(this: *mut Self) {
        if (*this).is_initialized {
            return;
        }
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let function = FunctionTemplate::make(
            (*this).isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let data = Local::<Value>::from_local_external(External::make(
            (*this).isolate,
            this as *mut rt::c_void,
            DECLARATION_CONTEXT_TAG,
        ));
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&((**(this as *const *const DeclarationContextVtable)).get_holder)(
                this,
                rt::same_bytes(function),
            )),
            &NamedPropertyHandlerConfiguration::new(
                Some(Self::handle_get_plain),
                Some(Self::handle_set_plain),
                Some(Self::handle_query_plain),
                None,
                None,
                Local::<Data>::from_local_value(data),
                property_handler_flags::NONE,
            ),
        );
        let context = Context::make(
            (*this).isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(FunctionTemplate::instance_template(
                Local::<FunctionTemplate>::arrow(&raw const function),
            )),
            MaybeLocal::<Value>::from_local(Local::<Value>::new()),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            (*this).isolate,
            &raw const context,
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        (*this).is_initialized = true;
        // Reset counts. Bootstrapping might have called into the interceptor.
        (*this).get_count = 0;
        (*this).set_count = 0;
        (*this).query_count = 0;
        Self::post_initialize_context(this, context);
    }

    pub unsafe fn check(
        this: *mut Self,
        source: *const i8,
        get: i32,
        set: i32,
        query: i32,
        expectations: Expectations,
        value: Local<Value>,
    ) {
        Self::initialize_if_needed(this);
        // A retry after a GC may pollute the counts, so perform gc now
        // to avoid that.
        invoke_minor_gc(Self::i_isolate(this));
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(catcher = TryCatch::construct((*this).isolate));
        TryCatch::set_verbose(catcher, true);
        let context = Isolate::get_current_context(Self::isolate(this));
        let mut script = Script::compile(
            context,
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                Self::isolate(this),
                source,
                NewStringType::Normal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        );
        if matches!(expectations, Expectations::EXPECT_ERROR) {
            check!(script.is_empty(), c"script.IsEmpty()");
            return;
        }
        check!(!script.is_empty(), c"!script.IsEmpty()");
        let mut result =
            Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&raw mut script)), context);
        check_eq!(get, Self::get_count(this), c"get == get_count()");
        check_eq!(set, Self::set_count(this), c"set == set_count()");
        check_eq!(query, Self::query_count(this), c"query == query_count()");
        if matches!(expectations, Expectations::EXPECT_RESULT) {
            check!(!TryCatch::has_caught(catcher), c"!catcher.HasCaught()");
            if !value.base.base.is_empty() {
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<Value>::arrow(&raw const value),
                        context,
                        MaybeLocal::<Value>::to_local_checked(&raw mut result)
                    )),
                    c"value->Equals(context, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            check!(matches!(expectations, Expectations::EXPECT_EXCEPTION), c"expectations == EXPECT_EXCEPTION");
            check!(TryCatch::has_caught(catcher), c"catcher.HasCaught()");
            if !value.base.base.is_empty() {
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<Value>::arrow(&raw const value),
                        context,
                        TryCatch::exception(catcher)
                    )),
                    c"value->Equals(context, catcher.Exception()).FromJust()"
                );
            }
        }
        // Clean slate for the next test.
        invoke_memory_reducing_major_gcs(Self::i_isolate(this));
    }

    /// The handlers are called as static functions that forward
    /// to the instance specific virtual methods.
    pub unsafe fn handle_get(key: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        let context = Self::get_instance(PropertyCallbackInfo::<Value>::data_v2::<
            { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX },
        >(info));
        (*context).get_count = (*context).get_count.wrapping_add(1);
        let result: Local<Value> = Self::get(context, key);
        if !result.base.base.is_empty() {
            ReturnValue::<Value>::set_non_empty::<Value>(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                result,
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn handle_set(
        key: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) -> Intercepted {
        let context = Self::get_instance(PropertyCallbackInfo::<Boolean>::data_v2::<
            { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX },
        >(info));
        (*context).set_count = (*context).set_count.wrapping_add(1);
        let maybe_result: Maybe<bool> = Self::set(context, key, value);
        let mut result = false;
        if Maybe::<bool>::to(&raw const maybe_result, &raw mut result) {
            if !result {
                ReturnValue::<Boolean>::set_false(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info));
            }
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn handle_query(key: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        let context = Self::get_instance(PropertyCallbackInfo::<Integer>::data_v2::<
            { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX },
        >(info));
        (*context).query_count = (*context).query_count.wrapping_add(1);
        let result: Local<Integer> =
            ((**(context as *const *const DeclarationContextVtable)).query)(context, rt::same_bytes(key));
        if !result.base.base.is_empty() {
            ReturnValue::<Integer>::set_non_empty::<Integer>(
                &mut PropertyCallbackInfo::<Integer>::get_return_value(info),
                result,
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn get_instance(data: Local<Data>) -> *mut Self {
        let value =
            External::value(Local::<External>::arrow(&Local::<External>::cast_data(data)), DECLARATION_CONTEXT_TAG);
        value as *mut Self
    }

    pub unsafe fn get(this: *mut Self, key: Local<Name>) -> Local<Value> { Local::new() }

    pub unsafe fn set(this: *mut Self, key: Local<Name>, value: Local<Value>) -> Maybe<bool> { nothing_bool() }

    pub unsafe fn query(this: *mut Self, key: Local<Name>) -> Local<Integer> { Local::new() }
}

/// Test global declaration of a property the interceptor doesn't know
/// about and doesn't handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestUnknownTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestUnknownTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(DeclarationContext, context = DeclarationContext::new());
            DeclarationContext::check(
                &raw mut context,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
        {
            rt::scoped!(DeclarationContext, context = DeclarationContext::new());
            DeclarationContext::check(&raw mut context, c"var x = 0; x".as_ptr(), /* access */ 1, /* initialization */ 1, 0, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
        }
        {
            rt::scoped!(DeclarationContext, context = DeclarationContext::new());
            DeclarationContext::check(
                &raw mut context,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                Expectations::EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestUnknownTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Unknown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    246,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 246),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 246),
            UniquePtrDeclsTestUnknownTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestUnknownTest>>(TestFactoryImplVtable::<
                    DeclsTestUnknownTest,
                >::new_decls_test_unknown_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestUnknownTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DECLS_TEST_UNKNOWN_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test global declaration of a property the interceptor doesn't know
        // about and doesn't handle.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestUnknownTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestUnknownTest),
    pub delete: unsafe fn(*mut DeclsTestUnknownTest),
    pub set_up: unsafe fn(*mut DeclsTestUnknownTest),
    pub tear_down: unsafe fn(*mut DeclsTestUnknownTest),
    pub test_body: unsafe fn(*mut DeclsTestUnknownTest),
    pub setup: unsafe fn(*mut DeclsTestUnknownTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_UNKNOWN_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestUnknownTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestUnknownTestVtable {
            destroy: DeclsTestUnknownTest::destroy,
            delete: |p0| unsafe {
                DeclsTestUnknownTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestUnknownTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentPropertyContext {
    pub base: DeclarationContext,
}

impl AbsentPropertyContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.base.vptr = &raw const ABSENT_PROPERTY_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeclarationContext::destroy(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn query(this: *mut Self, key: Local<Name>) -> Local<Integer> { Local::<Integer>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentPropertyContextVtable {
    pub destroy: unsafe fn(*mut AbsentPropertyContext),
    pub delete: unsafe fn(*mut AbsentPropertyContext),
    pub get: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<Value>,
    pub set: unsafe fn(*mut AbsentPropertyContext, usize, usize) -> Maybe<bool>,
    pub query: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<Integer>,
    pub post_initialize_context: unsafe fn(*mut AbsentPropertyContext, usize),
    pub get_holder: unsafe fn(*mut AbsentPropertyContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for AbsentPropertyContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbsentPropertyContext) { AbsentPropertyContext::destroy(this) }
}

pub static ABSENT_PROPERTY_CONTEXT_VTABLE: rt::Const<(rt::VTable<AbsentPropertyContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbsentPropertyContextVtable {
            destroy: AbsentPropertyContext::destroy,
            delete: |p0| unsafe {
                AbsentPropertyContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get: |p0, p1| unsafe { DeclarationContext::get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                DeclarationContext::set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { AbsentPropertyContext::query(p0, rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                DeclarationContext::post_initialize_context(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe {
                DeclarationContext::get_holder(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestAbsentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            DeclarationContext::check(
                &raw mut context.base,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            DeclarationContext::check(&raw mut context.base, c"var x = 0; x".as_ptr(), /* access */ 1, /* initialization */ 1, 0, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
        }
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            DeclarationContext::check(
                &raw mut context.base,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                Expectations::EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            DeclarationContext::check(
                &raw mut context.base,
                c"if (false) { var x = 0 }; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
    }
}

pub static DECLS_TEST_ABSENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_absent_test_test_info() {
    *DECLS_TEST_ABSENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestAbsentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Absent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 279),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 279),
            UniquePtrDeclsTestAbsentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestAbsentTest>>(TestFactoryImplVtable::<
                    DeclsTestAbsentTest,
                >::new_decls_test_absent_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestAbsentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DECLS_TEST_ABSENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestAbsentTest),
    pub delete: unsafe fn(*mut DeclsTestAbsentTest),
    pub set_up: unsafe fn(*mut DeclsTestAbsentTest),
    pub tear_down: unsafe fn(*mut DeclsTestAbsentTest),
    pub test_body: unsafe fn(*mut DeclsTestAbsentTest),
    pub setup: unsafe fn(*mut DeclsTestAbsentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_ABSENT_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestAbsentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestAbsentTestVtable {
            destroy: DeclsTestAbsentTest::destroy,
            delete: |p0| unsafe {
                DeclsTestAbsentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestAbsentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppearingPropertyContext {
    pub vptr: *const rt::Table,
    pub isolate: *mut Isolate,
    pub is_initialized: bool,
    pub context: Persistent<Context>,
    pub get_count: i32,
    pub set_count: i32,
    pub query_count: i32,
    pub state: AppearingPropertyContextState,
}

impl AppearingPropertyContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeclarationContext::destroy(this as *mut DeclarationContext); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AppearingPropertyContextState {
    DECLARE,
    INITIALIZE_IF_ASSIGN,
    UNKNOWN,
}

impl AppearingPropertyContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            vptr: std::ptr::null::<rt::Table>(),
            isolate: std::ptr::null_mut::<Isolate>(),
            is_initialized: false,
            context: rt::room!(Persistent<Context>),
            get_count: 0,
            set_count: 0,
            query_count: 0,
            state: AppearingPropertyContextState::DECLARE,
        };
        *(&raw mut this as *mut DeclarationContext) = DeclarationContext::new();
        this.vptr = &raw const APPEARING_PROPERTY_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this.state = AppearingPropertyContextState::DECLARE;
        this
    }

    #[inline]
    pub unsafe fn query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        match (*this).state {
            AppearingPropertyContextState::DECLARE => {
                // Force declaration by returning that the
                // property is absent.
                (*this).state = AppearingPropertyContextState::INITIALIZE_IF_ASSIGN;
                return Local::new();
            }
            AppearingPropertyContextState::INITIALIZE_IF_ASSIGN => {
                // Return that the property is present so we only get the
                // setter called when initializing with a value.
                (*this).state = AppearingPropertyContextState::UNKNOWN;
                return Integer::make(DeclarationContext::isolate(this as *const DeclarationContext), NONE as i32);
            }
            _ => {
                check!(matches!((*this).state, AppearingPropertyContextState::UNKNOWN), c"state_ == UNKNOWN");
            }
        }
        // Do the lookup in the object.
        Local::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AppearingPropertyContextVtable {
    pub destroy: unsafe fn(*mut AppearingPropertyContext),
    pub delete: unsafe fn(*mut AppearingPropertyContext),
    pub get: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<Value>,
    pub set: unsafe fn(*mut AppearingPropertyContext, usize, usize) -> Maybe<bool>,
    pub query: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<Integer>,
    pub post_initialize_context: unsafe fn(*mut AppearingPropertyContext, usize),
    pub get_holder: unsafe fn(*mut AppearingPropertyContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for AppearingPropertyContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AppearingPropertyContext) { AppearingPropertyContext::destroy(this) }
}

pub static APPEARING_PROPERTY_CONTEXT_VTABLE: rt::Const<(rt::VTable<AppearingPropertyContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AppearingPropertyContextVtable {
            destroy: AppearingPropertyContext::destroy,
            delete: |p0| unsafe {
                AppearingPropertyContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get: |p0, p1| unsafe { DeclarationContext::get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                DeclarationContext::set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { AppearingPropertyContext::query(p0, rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                DeclarationContext::post_initialize_context(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe {
                DeclarationContext::get_holder(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAppearingTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestAppearingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
            DeclarationContext::check(
                &raw mut context as *mut DeclarationContext,
                c"var x; x".as_ptr(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
        {
            rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
            DeclarationContext::check(&raw mut context as *mut DeclarationContext, c"var x = 0; x".as_ptr(), /* access */ 1, /* initialization */ 1, 0, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
        }
        {
            rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
            DeclarationContext::check(
                &raw mut context as *mut DeclarationContext,
                c"function x() { }; x".as_ptr(),
                /* access */ 1,
                1,
                1,
                Expectations::EXPECT_RESULT,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DECLS_TEST_APPEARING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_appearing_test_test_info() {
    *DECLS_TEST_APPEARING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestAppearingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Appearing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 343),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 343),
            UniquePtrDeclsTestAppearingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestAppearingTest>>(TestFactoryImplVtable::<
                    DeclsTestAppearingTest,
                >::new_decls_test_appearing_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestAppearingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DECLS_TEST_APPEARING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAppearingTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestAppearingTest),
    pub delete: unsafe fn(*mut DeclsTestAppearingTest),
    pub set_up: unsafe fn(*mut DeclsTestAppearingTest),
    pub tear_down: unsafe fn(*mut DeclsTestAppearingTest),
    pub test_body: unsafe fn(*mut DeclsTestAppearingTest),
    pub setup: unsafe fn(*mut DeclsTestAppearingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_APPEARING_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestAppearingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestAppearingTestVtable {
            destroy: DeclsTestAppearingTest::destroy,
            delete: |p0| unsafe {
                DeclsTestAppearingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestAppearingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistsInPrototypeContext {
    pub base: DeclarationContext,
}

impl ExistsInPrototypeContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeclarationContext::destroy(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        let made = DeclarationContext::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(DeclarationContext, query_count) + size_of::<i32>(),
        );
        (*this).base.vptr = &raw const EXISTS_IN_PROTOTYPE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        DeclarationContext::initialize_if_needed(this as *mut DeclarationContext);
    }

    #[inline]
    pub unsafe fn query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property exists in the prototype object.
        Integer::make(DeclarationContext::isolate(this as *const DeclarationContext), NONE as i32)
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn get_holder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const function))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExistsInPrototypeContextVtable {
    pub destroy: unsafe fn(*mut ExistsInPrototypeContext),
    pub delete: unsafe fn(*mut ExistsInPrototypeContext),
    pub get: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<Value>,
    pub set: unsafe fn(*mut ExistsInPrototypeContext, usize, usize) -> Maybe<bool>,
    pub query: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<Integer>,
    pub post_initialize_context: unsafe fn(*mut ExistsInPrototypeContext, usize),
    pub get_holder: unsafe fn(*mut ExistsInPrototypeContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for ExistsInPrototypeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExistsInPrototypeContext) { ExistsInPrototypeContext::destroy(this) }
}

pub static EXISTS_IN_PROTOTYPE_CONTEXT_VTABLE: rt::Const<(rt::VTable<ExistsInPrototypeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExistsInPrototypeContextVtable {
            destroy: ExistsInPrototypeContext::destroy,
            delete: |p0| unsafe {
                ExistsInPrototypeContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get: |p0, p1| unsafe { DeclarationContext::get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                DeclarationContext::set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { ExistsInPrototypeContext::query(p0, rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                DeclarationContext::post_initialize_context(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { ExistsInPrototypeContext::get_holder(p0, rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestExistsInPrototypeTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestExistsInPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Sanity check to make sure that the holder of the interceptor
        // really is the prototype object.
        {
            rt::object!(context = ExistsInPrototypeContext::construct());
            DeclarationContext::check(context as *mut DeclarationContext, c"this.x = 87; this.x".as_ptr(), 0, 0, 1, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 87)));
        }
        {
            rt::object!(context = ExistsInPrototypeContext::construct());
            DeclarationContext::check(
                context as *mut DeclarationContext,
                c"var x; x".as_ptr(),
                0,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
        {
            rt::object!(context = ExistsInPrototypeContext::construct());
            DeclarationContext::check(context as *mut DeclarationContext, c"var x = 0; x".as_ptr(), 0, 0, 0, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
        }
    }
}

pub static DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_exists_in_prototype_test_test_info() {
    *DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestExistsInPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExistsInPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    385,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 385),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 385),
            UniquePtrDeclsTestExistsInPrototypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestExistsInPrototypeTest>>(
                    TestFactoryImplVtable::<DeclsTestExistsInPrototypeTest>::new_decls_test_exists_in_prototype_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestExistsInPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestExistsInPrototypeTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestExistsInPrototypeTest),
    pub delete: unsafe fn(*mut DeclsTestExistsInPrototypeTest),
    pub set_up: unsafe fn(*mut DeclsTestExistsInPrototypeTest),
    pub tear_down: unsafe fn(*mut DeclsTestExistsInPrototypeTest),
    pub test_body: unsafe fn(*mut DeclsTestExistsInPrototypeTest),
    pub setup: unsafe fn(*mut DeclsTestExistsInPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestExistsInPrototypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestExistsInPrototypeTestVtable {
            destroy: DeclsTestExistsInPrototypeTest::destroy,
            delete: |p0| unsafe {
                DeclsTestExistsInPrototypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestExistsInPrototypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentInPrototypeContext {
    pub base: DeclarationContext,
}

impl AbsentInPrototypeContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.base.vptr = &raw const ABSENT_IN_PROTOTYPE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeclarationContext::destroy(this as *mut DeclarationContext); }

    #[inline]
    pub unsafe fn query(this: *mut Self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property is absent in the prototype object.
        Local::new()
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn get_holder(this: *mut Self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(&raw const function))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbsentInPrototypeContextVtable {
    pub destroy: unsafe fn(*mut AbsentInPrototypeContext),
    pub delete: unsafe fn(*mut AbsentInPrototypeContext),
    pub get: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<Value>,
    pub set: unsafe fn(*mut AbsentInPrototypeContext, usize, usize) -> Maybe<bool>,
    pub query: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<Integer>,
    pub post_initialize_context: unsafe fn(*mut AbsentInPrototypeContext, usize),
    pub get_holder: unsafe fn(*mut AbsentInPrototypeContext, usize) -> Local<ObjectTemplate>,
}

impl rt::Destroy for AbsentInPrototypeContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut AbsentInPrototypeContext) { AbsentInPrototypeContext::destroy(this) }
}

pub static ABSENT_IN_PROTOTYPE_CONTEXT_VTABLE: rt::Const<(rt::VTable<AbsentInPrototypeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbsentInPrototypeContextVtable {
            destroy: AbsentInPrototypeContext::destroy,
            delete: |p0| unsafe {
                AbsentInPrototypeContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get: |p0, p1| unsafe { DeclarationContext::get(p0 as *mut DeclarationContext, rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                DeclarationContext::set(p0 as *mut DeclarationContext, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { AbsentInPrototypeContext::query(p0, rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                DeclarationContext::post_initialize_context(p0 as *mut DeclarationContext, rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { AbsentInPrototypeContext::get_holder(p0, rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentInPrototypeTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestAbsentInPrototypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::scoped!(AbsentInPrototypeContext, context = AbsentInPrototypeContext::new());
            DeclarationContext::check(
                &raw mut context.base,
                c"if (false) { var x = 0; }; x".as_ptr(),
                0,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
        }
    }
}

pub static DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_absent_in_prototype_test_test_info() {
    *DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestAbsentInPrototypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AbsentInPrototype".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    421,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 421),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 421),
            UniquePtrDeclsTestAbsentInPrototypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestAbsentInPrototypeTest>>(
                    TestFactoryImplVtable::<DeclsTestAbsentInPrototypeTest>::new_decls_test_absent_in_prototype_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestAbsentInPrototypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentInPrototypeTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestAbsentInPrototypeTest),
    pub delete: unsafe fn(*mut DeclsTestAbsentInPrototypeTest),
    pub set_up: unsafe fn(*mut DeclsTestAbsentInPrototypeTest),
    pub tear_down: unsafe fn(*mut DeclsTestAbsentInPrototypeTest),
    pub test_body: unsafe fn(*mut DeclsTestAbsentInPrototypeTest),
    pub setup: unsafe fn(*mut DeclsTestAbsentInPrototypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestAbsentInPrototypeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestAbsentInPrototypeTestVtable {
            destroy: DeclsTestAbsentInPrototypeTest::destroy,
            delete: |p0| unsafe {
                DeclsTestAbsentInPrototypeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestAbsentInPrototypeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleContext {
    pub handle_scope: HandleScope,
    pub context: Local<Context>,
}

impl SimpleContext {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).handle_scope = HandleScope::new(Isolate::get_current());
        (*this).context = Context::make(
            Isolate::get_current(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const (*this).context));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Context::exit(Local::<Context>::arrow(&raw const (*this).context));
        HandleScope::destroy(&raw mut (*this).handle_scope);
    }

    #[inline]
    pub unsafe fn check(this: *mut Self, source: *const i8, expectations: Expectations, value: Local<Value>) {
        let isolate = Isolate::get_current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(catcher = TryCatch::construct(isolate));
        TryCatch::set_verbose(catcher, true);
        let mut script = Script::compile(
            (*this).context,
            MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                source,
                NewStringType::Normal,
                -1,
            )),
            std::ptr::null_mut::<ScriptOrigin>(),
        );
        if matches!(expectations, Expectations::EXPECT_ERROR) {
            check!(script.is_empty(), c"script.IsEmpty()");
            return;
        }
        check!(!script.is_empty(), c"!script.IsEmpty()");
        let mut result = Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&raw mut script)),
            (*this).context,
        );
        if matches!(expectations, Expectations::EXPECT_RESULT) {
            check!(!TryCatch::has_caught(catcher), c"!catcher.HasCaught()");
            if !value.base.base.is_empty() {
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<Value>::arrow(&raw const value),
                        (*this).context,
                        MaybeLocal::<Value>::to_local_checked(&raw mut result)
                    )),
                    c"value->Equals(context_, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            check!(matches!(expectations, Expectations::EXPECT_EXCEPTION), c"expectations == EXPECT_EXCEPTION");
            check!(TryCatch::has_caught(catcher), c"catcher.HasCaught()");
            if !value.base.base.is_empty() {
                check!(
                    Maybe::<bool>::from_just_mut(&mut Value::equals(
                        Local::<Value>::arrow(&raw const value),
                        (*this).context,
                        TryCatch::exception(catcher)
                    )),
                    c"value->Equals(context_, catcher.Exception()).FromJust()"
                );
            }
        }
    }
}

impl rt::Destroy for SimpleContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleContext) { SimpleContext::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptReferencesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"var x = 1; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"var x = 2; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2)));
            SimpleContext::check(context, c"x = 5; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
            SimpleContext::check(context, c"var x = 6; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 6)));
            SimpleContext::check(context, c"this.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 6)));
            SimpleContext::check(context, c"function x() { return 7 }; x()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 7)));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptReferencesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptReferences".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    474,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 474),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 474),
            UniquePtrDeclsTestCrossScriptReferencesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptReferencesTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptReferencesTest>::new_decls_test_cross_script_references_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptReferencesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptReferencesTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptReferencesTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptReferencesTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptReferencesTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptReferencesTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptReferencesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptReferencesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptReferencesTestVtable {
        destroy: DeclsTestCrossScriptReferencesTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptReferencesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptReferencesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesSimpleTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptReferencesSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"let x = 1; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(
                context,
                c"let x = 5; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_simple_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptReferencesSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptReferences_Simple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    489,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 489),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 489),
            UniquePtrDeclsTestCrossScriptReferencesSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptReferencesSimpleTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptReferencesSimpleTest>::new_decls_test_cross_script_references_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptReferencesSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesSimpleTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptReferencesSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptReferencesSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptReferencesSimpleTestVtable {
        destroy: DeclsTestCrossScriptReferencesSimpleTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptReferencesSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptReferencesSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesSimple2Test {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptReferencesSimple2Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        for k in 0..100i32 {
            rt::object!(context = SimpleContext::construct());
            let cond = k % 2 == 0;
            if cond {
                SimpleContext::check(
                    context,
                    c"let x = 1; x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
                SimpleContext::check(
                    context,
                    c"let z = 4; z".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            4,
                        ),
                    ),
                );
            } else {
                SimpleContext::check(
                    context,
                    c"let z = 1; z".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
                SimpleContext::check(
                    context,
                    c"let x = 4; x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            4,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"let y = 2; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), if cond { 1 } else { 4 })));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_simple2_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptReferencesSimple2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptReferences_Simple2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 501),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 501),
            UniquePtrDeclsTestCrossScriptReferencesSimple2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptReferencesSimple2Test>>(TestFactoryImplVtable::<DeclsTestCrossScriptReferencesSimple2Test>::new_decls_test_cross_script_references_simple2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptReferencesSimple2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesSimple2TestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptReferencesSimple2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptReferencesSimple2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptReferencesSimple2TestVtable {
        destroy: DeclsTestCrossScriptReferencesSimple2Test::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptReferencesSimple2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptReferencesSimple2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesHarmonyTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptReferencesHarmonyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Check that simple cross-script global scope access works.
        let mut decs: [*const i8; 9] = [
            c"'use strict'; var x = 1; x".as_ptr(),
            c"x".as_ptr(),
            c"'use strict'; function x() { return 1 }; x()".as_ptr(),
            c"x()".as_ptr(),
            c"'use strict'; let x = 1; x".as_ptr(),
            c"x".as_ptr(),
            c"'use strict'; const x = 1; x".as_ptr(),
            c"x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut i: i32 = 0;
        while !(*(&raw mut decs as *mut *const i8).offset(i as isize)).is_null() {
            {
                rt::object!(context = SimpleContext::construct());
                SimpleContext::check(
                    context,
                    *(&raw mut decs as *mut *const i8).offset(i as isize),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
                SimpleContext::check(
                    context,
                    *(&raw mut decs as *mut *const i8).offset(i.wrapping_add(1) as isize),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
            }
            i = i.wrapping_add(2);
        }
        // Check that cross-script global scope access works with late declarations.
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                /* dynamic lookup */ c"function d0() { return x0 }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(context, c"this.x0 = -1;d0()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), -1)));
            SimpleContext::check(context, c"'use strict';function f0() { let y = 10; return x0 + y }function g0() { let y = 10; return eval('x0 + y') }function h0() { let y = 10; return (1,eval)('x0') + y }x0 + f0() + g0() + h0()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 26)));
            SimpleContext::check(context, c"'use strict';let x1 = 1;function f1() { let y = 10; return x1 + y }function g1() { let y = 10; return eval('x1 + y') }function h1() { let y = 10; return (1,eval)('x1') + y }function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}function j1() { let y = 10; return eval('x2 + y') }function k1() { let y = 10; return (1,eval)('x2') + y }function cl() {   let y = 10;   return {     f: function(){ return x1 + y },    g: function(){ return eval('x1 + y') },    h: function(){ return (1,eval)('x1') + y },    i: function(){      return (typeof x2 == 'undefined' ? 0 : 2) + y    },    j: function(){ return eval('x2 + y') },    k: function(){ return (1,eval)('x2') + y },  }}let o = cl();x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"o.f() + o.g() + o.h();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 33)));
            SimpleContext::check(context, c"i1() + o.i();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 20)));
            SimpleContext::check(context, c"'use strict';let x2 = 2;function f2() { let y = 20; return x2 + y }function g2() { let y = 20; return eval('x2 + y') }function h2() { let y = 20; return (1,eval)('x2') + y }function i2() { let y = 20; return x1 + y }function j2() { let y = 20; return eval('x1 + y') }function k2() { let y = 20; return (1,eval)('x1') + y }x2 + eval('x2') + (1,eval)('x2') + f2() + g2() + h2();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 72)));
            SimpleContext::check(context, c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"i1() + j1() + k1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"i2() + j2() + k2();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 63)));
            SimpleContext::check(context, c"o.f() + o.g() + o.h();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 33)));
            SimpleContext::check(context, c"o.i() + o.j() + o.k();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"i1() + o.i();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 24)));
            SimpleContext::check(context, c"'use strict';let x0 = 100;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 730)));
            SimpleContext::check(context, c"x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 730)));
            SimpleContext::check(context, c"delete this.x0;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 730)));
            SimpleContext::check(context, c"this.x1 = 666;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
            SimpleContext::check(context, c"delete this.x1;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 36)));
        }
        // Check that caching does respect scopes.
        {
            rt::object!(context = SimpleContext::construct());
            let script1: *const i8 = c"(function(){ return y1 })()".as_ptr();
            let script2: *const i8 = c"(function(){ return y2 })()".as_ptr();
            SimpleContext::check(context, script1, Expectations::EXPECT_EXCEPTION, Local::<Value>::new());
            SimpleContext::check(context, c"this.y1 = 1; this.y2 = 2; 0;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
            SimpleContext::check(context, script1, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"'use strict'; let y1 = 3; 0;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
            SimpleContext::check(context, script1, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 3)));
            SimpleContext::check(context, c"y1 = 4;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 4)));
            SimpleContext::check(context, script1, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 4)));
            SimpleContext::check(context, script2, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 2)));
            SimpleContext::check(context, c"'use strict'; let y2 = 5; 0;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
            SimpleContext::check(context, script1, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 4)));
            SimpleContext::check(context, script2, Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_harmony_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptReferencesHarmonyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptReferencesHarmony".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    521,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 521),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 521),
            UniquePtrDeclsTestCrossScriptReferencesHarmonyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptReferencesHarmonyTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptReferencesHarmonyTest>::new_decls_test_cross_script_references_harmony_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptReferencesHarmonyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesHarmonyTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptReferencesHarmonyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptReferencesHarmonyTestVtable {
        destroy: DeclsTestCrossScriptReferencesHarmonyTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptReferencesHarmonyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptReferencesHarmonyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesHarmonyRegressTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptReferencesHarmonyRegressTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(context = SimpleContext::construct());
        SimpleContext::check(context, c"'use strict';function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}i1();i1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
        SimpleContext::check(context, c"'use strict';let x2 = 2; i1();".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 12)));
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_harmony_regress_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptReferencesHarmonyRegressTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptReferencesHarmonyRegress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    663,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 663),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 663),
            UniquePtrDeclsTestCrossScriptReferencesHarmonyRegressTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptReferencesHarmonyRegressTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptReferencesHarmonyRegressTest>::new_decls_test_cross_script_references_harmony_regress_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptReferencesHarmonyRegressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesHarmonyRegressTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptReferencesHarmonyRegressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptReferencesHarmonyRegressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptReferencesHarmonyRegressTestVtable {
        destroy: DeclsTestCrossScriptReferencesHarmonyRegressTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptReferencesHarmonyRegressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptReferencesHarmonyRegressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestGlobalLexicalOSRTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestGlobalLexicalOSRTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        rt::object!(context = SimpleContext::construct());
        SimpleContext::check(context, c"'use strict';let x = 1; x;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
        SimpleContext::check(context, c"'use strict';let y = 2*x;++x;let z = 0;const limit = 100000;for (var i = 0; i < limit; ++i) {  z += x + y;}z;".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 400000)));
    }
}

pub static DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_global_lexical_osr_test_test_info() {
    *DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestGlobalLexicalOSRTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GlobalLexicalOSR".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    680,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 680),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 680),
            UniquePtrDeclsTestGlobalLexicalOSRTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestGlobalLexicalOSRTest>>(
                    TestFactoryImplVtable::<DeclsTestGlobalLexicalOSRTest>::new_decls_test_global_lexical_osr_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestGlobalLexicalOSRTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestGlobalLexicalOSRTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest),
    pub delete: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest),
    pub set_up: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest),
    pub tear_down: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest),
    pub test_body: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest),
    pub setup: unsafe fn(*mut DeclsTestGlobalLexicalOSRTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestGlobalLexicalOSRTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestGlobalLexicalOSRTestVtable {
            destroy: DeclsTestGlobalLexicalOSRTest::destroy,
            delete: |p0| unsafe {
                DeclsTestGlobalLexicalOSRTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestGlobalLexicalOSRTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptConflictsTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptConflictsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).use_strict, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let mut firsts: [*const i8; 5] = [
            c"var x = 1; x".as_ptr(),
            c"function x() { return 1 }; x()".as_ptr(),
            c"let x = 1; x".as_ptr(),
            c"const x = 1; x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut seconds: [*const i8; 5] = [
            c"var x = 2; x".as_ptr(),
            c"function x() { return 2 }; x()".as_ptr(),
            c"let x = 2; x".as_ptr(),
            c"const x = 2; x".as_ptr(),
            std::ptr::null::<i8>(),
        ];
        let mut i: i32 = 0;
        while !(*(&raw mut firsts as *mut *const i8).offset(i as isize)).is_null() {
            let mut j: i32 = 0;
            while !(*(&raw mut seconds as *mut *const i8).offset(j as isize)).is_null() {
                {
                    rt::object!(context = SimpleContext::construct());
                    SimpleContext::check(
                        context,
                        *(&raw mut firsts as *mut *const i8).offset(i as isize),
                        Expectations::EXPECT_RESULT,
                        Local::<Value>::from_local_number(Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        )),
                    );
                    let success_case = i < 2 && j < 2;
                    let mut success_result = Local::<Value>::new();
                    if success_case {
                        success_result = Local::<Value>::from_local_number(Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            2,
                        ));
                    }
                    SimpleContext::check(
                        context,
                        *(&raw mut seconds as *mut *const i8).offset(j as isize),
                        if success_case { Expectations::EXPECT_RESULT } else { Expectations::EXPECT_EXCEPTION },
                        success_result,
                    );
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_conflicts_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptConflictsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptConflicts".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    703,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 703),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 703),
            UniquePtrDeclsTestCrossScriptConflictsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptConflictsTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptConflictsTest>::new_decls_test_cross_script_conflicts_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptConflictsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptConflictsTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptConflictsTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptConflictsTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptConflictsTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptConflictsTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptConflictsTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptConflictsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptConflictsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptConflictsTestVtable {
        destroy: DeclsTestCrossScriptConflictsTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptConflictsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptConflictsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptDynamicLookupTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptDynamicLookupTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            let undefined_string = String::new_from_utf8_literal_with_type::<10, 10>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"undefined\0"), NewStringType::Internalized);
            let number_string = String::new_from_utf8_literal_with_type::<7, 7>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"number\0"), NewStringType::Internalized);
            SimpleContext::check(context, c"function f(o) { with(o) { return x; } }function g(o) { with(o) { x = 15; } }function h(o) { with(o) { return typeof x; } }".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
            SimpleContext::check(
                context,
                c"h({})".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local(undefined_string),
            );
            SimpleContext::check(context, c"'use strict';let x = 1;f({})".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"'use strict';g({});0".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 0)));
            SimpleContext::check(context, c"f({})".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(
                context,
                c"h({})".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local(number_string),
            );
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_dynamic_lookup_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptDynamicLookupTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptDynamicLookup".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    727,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 727),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 727),
            UniquePtrDeclsTestCrossScriptDynamicLookupTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptDynamicLookupTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptDynamicLookupTest>::new_decls_test_cross_script_dynamic_lookup_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptDynamicLookupTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptDynamicLookupTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptDynamicLookupTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptDynamicLookupTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptDynamicLookupTestVtable {
        destroy: DeclsTestCrossScriptDynamicLookupTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptDynamicLookupTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptDynamicLookupTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptGlobalTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptGlobalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"var global = this;global.x = 255;x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 255)));
            SimpleContext::check(context, c"'use strict';let x = 1;global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 255)));
            SimpleContext::check(context, c"global.x = 15; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"x = 221; global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(context, c"z = 15;function f() { return z; };for (var k = 0; k < 3; k++) { f(); }f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(context, c"'use strict';let z = 5; f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
            SimpleContext::check(context, c"function f() { konst = 10; return konst; };f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            SimpleContext::check(
                context,
                c"'use strict';const konst = 255;f()".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_global_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptGlobalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptGlobal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    757,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 757),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 757),
            UniquePtrDeclsTestCrossScriptGlobalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptGlobalTest>>(
                    TestFactoryImplVtable::<DeclsTestCrossScriptGlobalTest>::new_decls_test_cross_script_global_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptGlobalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptGlobalTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptGlobalTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptGlobalTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptGlobalTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptGlobalTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptGlobalTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptGlobalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestCrossScriptGlobalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestCrossScriptGlobalTestVtable {
            destroy: DeclsTestCrossScriptGlobalTest::destroy,
            delete: |p0| unsafe {
                DeclsTestCrossScriptGlobalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestCrossScriptGlobalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptStaticLookupUndeclaredTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptStaticLookupUndeclaredTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            let undefined_string = String::new_from_utf8_literal_with_type::<10, 10>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"undefined\0"), NewStringType::Internalized);
            let number_string = String::new_from_utf8_literal_with_type::<7, 7>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"number\0"), NewStringType::Internalized);
            SimpleContext::check(
                context,
                c"function f(o) { return x; }function g(v) { x = v; }function h(o) { return typeof x; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(
                context,
                c"h({})".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local(undefined_string),
            );
            SimpleContext::check(context, c"'use strict';let x = 1;f({})".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"'use strict';g(15);x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(
                context,
                c"h({})".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local(number_string),
            );
            SimpleContext::check(context, c"f({})".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(
                context,
                c"h({})".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local(number_string),
            );
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_static_lookup_undeclared_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptStaticLookupUndeclaredTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptStaticLookupUndeclared".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    797,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 797),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 797),
            UniquePtrDeclsTestCrossScriptStaticLookupUndeclaredTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptStaticLookupUndeclaredTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptStaticLookupUndeclaredTest>::new_decls_test_cross_script_static_lookup_undeclared_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptStaticLookupUndeclaredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptStaticLookupUndeclaredTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptStaticLookupUndeclaredTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptStaticLookupUndeclaredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptStaticLookupUndeclaredTestVtable {
        destroy: DeclsTestCrossScriptStaticLookupUndeclaredTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptStaticLookupUndeclaredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptStaticLookupUndeclaredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptLoadICsTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptLoadICsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"x = 15;function f() { return x; };function g() { return x; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(context, c"'use strict';let x = 5;f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"g()".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            5,
                        ),
                    ),
                );
            }
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f()".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            5,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(g); g()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
        }
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"x = 15;function f() { return x; }%PrepareFunctionForOptimization(f);f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f()".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            15,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 15)));
            SimpleContext::check(context, c"'use strict';let x = 5;%PrepareFunctionForOptimization(f);f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f()".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            5,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f()".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 5)));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_load_ics_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptLoadICsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptLoadICs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    828,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 828),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 828),
            UniquePtrDeclsTestCrossScriptLoadICsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptLoadICsTest>>(
                    TestFactoryImplVtable::<DeclsTestCrossScriptLoadICsTest>::new_decls_test_cross_script_load_ics_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptLoadICsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptLoadICsTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptLoadICsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptLoadICsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptLoadICsTestVtable {
        destroy: DeclsTestCrossScriptLoadICsTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptLoadICsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptLoadICsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptStoreICsTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptStoreICsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"var global = this;x = 15;function f(v) { x = v; };function g(v) { x = v; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f(10); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            SimpleContext::check(context, c"'use strict';let x = 5;f(7); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 7)));
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"g(31); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            31,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f(32); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            32,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(g); g(18); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 18)));
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f(33); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 33)));
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
        }
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"var global = this;x = 15;function f(v) { x = v; };%PrepareFunctionForOptimization(f);f(10); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 10)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f(18); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            18,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f(20); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 20)));
            SimpleContext::check(context, c"'use strict';let x = 5;f(8); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 8)));
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 20)));
            for _ in 0..3i32 {
                SimpleContext::check(
                    context,
                    c"f(13); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            13,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 20)));
            SimpleContext::check(context, c"%PrepareFunctionForOptimization(f);%OptimizeFunctionOnNextCall(f); f(41); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 41)));
            SimpleContext::check(context, c"global.x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 20)));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_store_ics_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptStoreICsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptStoreICs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    886,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 886),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 886),
            UniquePtrDeclsTestCrossScriptStoreICsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptStoreICsTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptStoreICsTest>::new_decls_test_cross_script_store_ics_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptStoreICsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptStoreICsTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptStoreICsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptStoreICsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptStoreICsTestVtable {
        destroy: DeclsTestCrossScriptStoreICsTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptStoreICsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptStoreICsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptAssignmentToConstTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestCrossScriptAssignmentToConstTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { x = 27; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(context, c"'use strict';const x = 1; x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(
                context,
                c"%PrepareFunctionForOptimization(f);f();".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            SimpleContext::check(context, c"x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(context, c"f();".as_ptr(), Expectations::EXPECT_EXCEPTION, Local::<Value>::new());
            SimpleContext::check(context, c"x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(
                context,
                c"%OptimizeFunctionOnNextCall(f);f();".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            SimpleContext::check(context, c"x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_assignment_to_const_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestCrossScriptAssignmentToConstTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CrossScriptAssignmentToConst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 955),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 955),
            UniquePtrDeclsTestCrossScriptAssignmentToConstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestCrossScriptAssignmentToConstTest>>(TestFactoryImplVtable::<DeclsTestCrossScriptAssignmentToConstTest>::new_decls_test_cross_script_assignment_to_const_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestCrossScriptAssignmentToConstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptAssignmentToConstTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest),
    pub delete: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest),
    pub set_up: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest),
    pub tear_down: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest),
    pub test_body: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest),
    pub setup: unsafe fn(*mut DeclsTestCrossScriptAssignmentToConstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_VTABLE: rt::Const<(
    rt::VTable<DeclsTestCrossScriptAssignmentToConstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeclsTestCrossScriptAssignmentToConstTestVtable {
        destroy: DeclsTestCrossScriptAssignmentToConstTest::destroy,
        delete: |p0| unsafe {
            DeclsTestCrossScriptAssignmentToConstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeclsTestCrossScriptAssignmentToConstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress425510Test {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestRegress425510Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"'use strict'; o; const o = 10".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            for _ in 0..100i32 {
                SimpleContext::check(
                    context,
                    c"o.prototype".as_ptr(),
                    Expectations::EXPECT_EXCEPTION,
                    Local::<Value>::new(),
                );
            }
        }
    }
}

pub static DECLS_TEST_REGRESS425510_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress425510_test_test_info() {
    *DECLS_TEST_REGRESS425510_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestRegress425510Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress425510".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    976,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 976),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 976),
            UniquePtrDeclsTestRegress425510Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<DeclsTestRegress425510Test>>(TestFactoryImplVtable::<
                        DeclsTestRegress425510Test,
                    >::new_decls_test_regress425510_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestRegress425510Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_REGRESS425510_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress425510TestVtable {
    pub destroy: unsafe fn(*mut DeclsTestRegress425510Test),
    pub delete: unsafe fn(*mut DeclsTestRegress425510Test),
    pub set_up: unsafe fn(*mut DeclsTestRegress425510Test),
    pub tear_down: unsafe fn(*mut DeclsTestRegress425510Test),
    pub test_body: unsafe fn(*mut DeclsTestRegress425510Test),
    pub setup: unsafe fn(*mut DeclsTestRegress425510Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_REGRESS425510_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestRegress425510TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestRegress425510TestVtable {
            destroy: DeclsTestRegress425510Test::destroy,
            delete: |p0| unsafe {
                DeclsTestRegress425510Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestRegress425510Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress3941Test {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestRegress3941Test {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { x = 1; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Train ICs.
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { x = 1; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::check(
                    context,
                    c"f(); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
            }
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Optimize.
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { x = 1; };%PrepareFunctionForOptimization(f);".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::check(
                    context,
                    c"f(); x".as_ptr(),
                    Expectations::EXPECT_RESULT,
                    Local::<Value>::from_local_number(
                        Number::make_i32(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            ),
                            1,
                        ),
                    ),
                );
            }
            SimpleContext::check(context, c"%OptimizeFunctionOnNextCall(f); f(); x".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 1)));
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DECLS_TEST_REGRESS3941_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress3941_test_test_info() {
    *DECLS_TEST_REGRESS3941_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestRegress3941Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress3941".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    992,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 992),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 992),
            UniquePtrDeclsTestRegress3941Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<DeclsTestRegress3941Test>>(TestFactoryImplVtable::<
                        DeclsTestRegress3941Test,
                    >::new_decls_test_regress3941_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestRegress3941Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DECLS_TEST_REGRESS3941_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress3941TestVtable {
    pub destroy: unsafe fn(*mut DeclsTestRegress3941Test),
    pub delete: unsafe fn(*mut DeclsTestRegress3941Test),
    pub set_up: unsafe fn(*mut DeclsTestRegress3941Test),
    pub tear_down: unsafe fn(*mut DeclsTestRegress3941Test),
    pub test_body: unsafe fn(*mut DeclsTestRegress3941Test),
    pub setup: unsafe fn(*mut DeclsTestRegress3941Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_REGRESS3941_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestRegress3941TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestRegress3941TestVtable {
            destroy: DeclsTestRegress3941Test::destroy,
            delete: |p0| unsafe {
                DeclsTestRegress3941Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestRegress3941Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress3941ReadsTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestRegress3941ReadsTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _handle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { return x; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Train ICs.
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { return x; }".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::check(context, c"f()".as_ptr(), Expectations::EXPECT_EXCEPTION, Local::<Value>::new());
            }
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
        {
            // Optimize.
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"function f() { return x; };%PrepareFunctionForOptimization(f);".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            for _ in 0..4i32 {
                SimpleContext::check(context, c"f()".as_ptr(), Expectations::EXPECT_EXCEPTION, Local::<Value>::new());
            }
            SimpleContext::check(
                context,
                c"%OptimizeFunctionOnNextCall(f);".as_ptr(),
                Expectations::EXPECT_RESULT,
                Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ))),
            );
            SimpleContext::check(
                context,
                c"'use strict'; f(); let x = 2; x".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
        }
    }
}

pub static DECLS_TEST_REGRESS3941_READS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress3941_reads_test_test_info() {
    *DECLS_TEST_REGRESS3941_READS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestRegress3941ReadsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Regress3941_Reads".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1032,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1032),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1032),
            UniquePtrDeclsTestRegress3941ReadsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestRegress3941ReadsTest>>(
                    TestFactoryImplVtable::<DeclsTestRegress3941ReadsTest>::new_decls_test_regress3941_reads_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestRegress3941ReadsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_REGRESS3941_READS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestRegress3941ReadsTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestRegress3941ReadsTest),
    pub delete: unsafe fn(*mut DeclsTestRegress3941ReadsTest),
    pub set_up: unsafe fn(*mut DeclsTestRegress3941ReadsTest),
    pub tear_down: unsafe fn(*mut DeclsTestRegress3941ReadsTest),
    pub test_body: unsafe fn(*mut DeclsTestRegress3941ReadsTest),
    pub setup: unsafe fn(*mut DeclsTestRegress3941ReadsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_REGRESS3941_READS_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestRegress3941ReadsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestRegress3941ReadsTestVtable {
            destroy: DeclsTestRegress3941ReadsTest::destroy,
            delete: |p0| unsafe {
                DeclsTestRegress3941ReadsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestRegress3941ReadsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestTestUsingTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestTestUsingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(context, c"using x = 42;".as_ptr(), Expectations::EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::check(
                context,
                c"{using await x = 1;}".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"{using \n x = 1;}".as_ptr(),
                Expectations::EXPECT_EXCEPTION,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"{using {x} = {x:5};}".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"{for(using x in [1, 2, 3]){\n console.log(x);}}".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"{for(using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}}".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"{for(using\n x = 0; x < 10 ; x++) {\n console.log(x);}) {}}".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(context, c"{var using; \n using = 42;}".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_number(Number::make_i32(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 42)));
            SimpleContext::check(context, c"let label = \"1\"; \n switch (label) { \n case 1: \n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  }".as_ptr(), Expectations::EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::check(context, c"let label = \"1\"; \n switch (label) { \n case 1: {\n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  } }".as_ptr(), Expectations::EXPECT_RESULT, Local::<Value>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
        }
    }
}

pub static DECLS_TEST_TEST_USING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_test_using_test_test_info() {
    *DECLS_TEST_TEST_USING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestTestUsingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestUsing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1072,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1072),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1072),
            UniquePtrDeclsTestTestUsingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestTestUsingTest>>(TestFactoryImplVtable::<
                    DeclsTestTestUsingTest,
                >::new_decls_test_test_using_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestTestUsingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DECLS_TEST_TEST_USING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestTestUsingTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestTestUsingTest),
    pub delete: unsafe fn(*mut DeclsTestTestUsingTest),
    pub set_up: unsafe fn(*mut DeclsTestTestUsingTest),
    pub tear_down: unsafe fn(*mut DeclsTestTestUsingTest),
    pub test_body: unsafe fn(*mut DeclsTestTestUsingTest),
    pub setup: unsafe fn(*mut DeclsTestTestUsingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_TEST_USING_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestTestUsingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestTestUsingTestVtable {
            destroy: DeclsTestTestUsingTest::destroy,
            delete: |p0| unsafe {
                DeclsTestTestUsingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestTestUsingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestTestAwaitUsingTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl DeclsTestTestAwaitUsingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            rt::object!(context = SimpleContext::construct());
            SimpleContext::check(
                context,
                c"await using x = 42;".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {await using = 1;} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {await using await x = 1;} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {await using {x} = {x:5};} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {for(await using x in [1, 2, 3]){\n console.log(x);}} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {for(await using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}} \n f();"
                    .as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {for(await \n using x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {for(await using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(
                context,
                c"async function f() {for(await \n using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();"
                    .as_ptr(),
                Expectations::EXPECT_ERROR,
                Local::<Value>::new(),
            );
            SimpleContext::check(context, c"class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n } ".as_ptr(), Expectations::EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::check(context, c"async function f() { \n  class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n  } } \n  f(); ".as_ptr(), Expectations::EXPECT_ERROR, Local::<Value>::new());
            SimpleContext::check(context, c"async function f() {let label = \"1\"; \n switch (label){ \n case 1: \n let y = 2;\n await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n }} \n f();".as_ptr(), Expectations::EXPECT_ERROR, Local::<Value>::new());
        }
    }
}

pub static DECLS_TEST_TEST_AWAIT_USING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_decls_test_test_await_using_test_test_info() {
    *DECLS_TEST_TEST_AWAIT_USING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeclsTestTestAwaitUsingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeclsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestAwaitUsing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/parser/decls-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1110,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1110),
            SuiteApiResolver::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".as_ptr(), 1110),
            UniquePtrDeclsTestTestAwaitUsingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeclsTestTestAwaitUsingTest>>(
                    TestFactoryImplVtable::<DeclsTestTestAwaitUsingTest>::new_decls_test_test_await_using_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeclsTestTestAwaitUsingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const DECLS_TEST_TEST_AWAIT_USING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestTestAwaitUsingTestVtable {
    pub destroy: unsafe fn(*mut DeclsTestTestAwaitUsingTest),
    pub delete: unsafe fn(*mut DeclsTestTestAwaitUsingTest),
    pub set_up: unsafe fn(*mut DeclsTestTestAwaitUsingTest),
    pub tear_down: unsafe fn(*mut DeclsTestTestAwaitUsingTest),
    pub test_body: unsafe fn(*mut DeclsTestTestAwaitUsingTest),
    pub setup: unsafe fn(*mut DeclsTestTestAwaitUsingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DECLS_TEST_TEST_AWAIT_USING_TEST_VTABLE: rt::Const<(rt::VTable<DeclsTestTestAwaitUsingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeclsTestTestAwaitUsingTestVtable {
            destroy: DeclsTestTestAwaitUsingTest::destroy,
            delete: |p0| unsafe {
                DeclsTestTestAwaitUsingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeclsTestTestAwaitUsingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
