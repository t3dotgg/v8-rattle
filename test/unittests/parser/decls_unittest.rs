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

use std::ptr;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external::External;
use crate::include::v8_function_callback::PropertyCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, nothing};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Boolean, Integer, Name, NewStringType, Number, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, Intercepted, NamedPropertyHandlerConfiguration, ObjectTemplate,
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
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::heap::heap_utils::{invoke_memory_reducing_major_gcs, invoke_minor_gc};
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub is_initialized: bool,
    pub context: Persistent<Context>,
    pub get_count: i32,
    pub set_count: i32,
    pub query_count: i32,
}

impl DeclarationContext {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DECLARATION_CONTEXT_VTABLE));
        if self.is_initialized {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Local::make_persistent_base(self.isolate, self.context.base.p());
            context.exit();
            self.context.reset();
        }
        self.context.destroy();
    }

    #[inline]
    pub unsafe fn get_count(&self) -> i32 { self.get_count }

    #[inline]
    pub unsafe fn set_count(&self) -> i32 { self.set_count }

    #[inline]
    pub unsafe fn query_count(&self) -> i32 { self.query_count }

    #[inline(always)]
    pub unsafe fn dyn_query(&self, key: Local<Name>) -> Local<Integer> {
        ((*self.p().cast::<Ptr<DeclarationContextVtable>>()).query)(self.p().raw(), rt::same_bytes(key))
    }

    /// Perform optional initialization steps on the context after it has
    /// been created. Defaults to none but may be overwritten.
    #[inline]
    pub unsafe fn post_initialize_context(&self, context: Local<Context>) {}

    #[inline(always)]
    pub unsafe fn dyn_get_holder(&self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        ((*self.p().cast::<Ptr<DeclarationContextVtable>>()).get_holder)(self.p().raw(), rt::same_bytes(function))
    }

    /// Get the holder for the interceptor. Default to the instance template
    /// but may be overwritten.
    #[inline]
    pub unsafe fn get_holder(&self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        function.instance_template()
    }

    pub unsafe fn handle_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
        Self::handle_get(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    pub unsafe fn handle_set_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
        Self::handle_set(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2)) as u32
    }

    pub unsafe fn handle_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
        Self::handle_query(rt::same_bytes(p0), Ptr::new(p1)) as u32
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }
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
    unsafe fn destroy(this: *mut DeclarationContext) { DeclarationContext::destroy(&*this) }
}

pub static DECLARATION_CONTEXT_VTABLE: rt::Const<(rt::VTable<DeclarationContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeclarationContextVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get: |p0, p1| unsafe { (*p0).get(rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe { (*p0).set(rt::same_bytes(p1), rt::same_bytes(p2)) },
            query: |p0, p1| unsafe { (*p0).query(rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe { (*p0).post_initialize_context(rt::same_bytes(p1)) },
            get_holder: |p0, p1| unsafe { (*p0).get_holder(rt::same_bytes(p1)) },
        },
    },));

impl DeclarationContext {
    pub unsafe fn new() -> Self {
        Self {
            vptr: Ptr::new(rt::table!(DECLARATION_CONTEXT_VTABLE)),
            isolate: Isolate::get_current(),
            is_initialized: false,
            context: Persistent::new(),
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
    pub unsafe fn initialize_if_needed(&self) {
        if self.is_initialized {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let function = FunctionTemplate::make(
            self.isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let data =
            Local::<Value>::from_local_external(External::make(self.isolate, self.p().cast(), DECLARATION_CONTEXT_TAG));
        self.dyn_get_holder(function).set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            Some(Self::handle_get_plain),
            Some(Self::handle_set_plain),
            Some(Self::handle_query_plain),
            None,
            None,
            Local::<Data>::from_local_value(data),
            property_handler_flags::NONE,
        )));
        let context = Context::make(
            self.isolate,
            Ptr::null(),
            MaybeLocal::from_local(function.instance_template()),
            MaybeLocal::from_local(Local::<Value>::new()),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.reset_with_isolate(self.isolate, context.p());
        context.enter();
        self.m().is_initialized = true;
        // Reset counts. Bootstrapping might have called into the interceptor.
        self.m().get_count = 0;
        self.m().set_count = 0;
        self.m().query_count = 0;
        self.post_initialize_context(context);
    }

    pub unsafe fn check(
        &self,
        source: Ptr<i8>,
        get: i32,
        set: i32,
        query: i32,
        expectations: Expectations,
        value: Local<Value>,
    ) {
        self.initialize_if_needed();
        // A retry after a GC may pollute the counts, so perform gc now
        // to avoid that.
        invoke_minor_gc(self.i_isolate());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(catcher = TryCatch::construct(self.isolate));
        catcher.set_verbose(true);
        let context = self.isolate().get_current_context();
        let script = Script::compile(
            context,
            Ptr::to(&mut String::new_from_utf8(self.isolate(), source, NewStringType::Normal, -1)).to_local_checked(),
            Ptr::null(),
        );
        if matches!(expectations, Expectations::EXPECT_ERROR) {
            check!(script.is_empty(), c"script.IsEmpty()");
            return;
        }
        check!(!script.is_empty(), c"!script.IsEmpty()");
        let result = script.to_local_checked().run(context);
        check_eq!(get, self.get_count(), c"get == get_count()");
        check_eq!(set, self.set_count(), c"set == set_count()");
        check_eq!(query, self.query_count(), c"query == query_count()");
        if matches!(expectations, Expectations::EXPECT_RESULT) {
            check!(!catcher.has_caught(), c"!catcher.HasCaught()");
            if !value.base.is_empty() {
                check!(
                    Ptr::to(&mut value.equals(context, result.to_local_checked())).from_just_move(),
                    c"value->Equals(context, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            check!(matches!(expectations, Expectations::EXPECT_EXCEPTION), c"expectations == EXPECT_EXCEPTION");
            check!(catcher.has_caught(), c"catcher.HasCaught()");
            if !value.base.is_empty() {
                check!(
                    Ptr::to(&mut value.equals(context, catcher.exception())).from_just_move(),
                    c"value->Equals(context, catcher.Exception()).FromJust()"
                );
            }
        }
        // Clean slate for the next test.
        invoke_memory_reducing_major_gcs(self.i_isolate());
    }

    /// The handlers are called as static functions that forward
    /// to the instance specific virtual methods.
    pub unsafe fn handle_get(key: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
        let context = Self::get_instance(info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>());
        context.m().get_count = context.get_count.wrapping_add(1);
        let result = context.get(key);
        if !result.base.is_empty() {
            Ptr::to(&mut info.get_return_value()).set_non_empty(result);
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn handle_set(
        key: Local<Name>,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) -> Intercepted {
        let context = Self::get_instance(info.data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>());
        context.m().set_count = context.set_count.wrapping_add(1);
        let maybe_result = context.set(key, value);
        let mut result = false;
        if maybe_result.to(result.p()) {
            if !result {
                Ptr::to(&mut info.get_return_value()).set_false();
            }
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn handle_query(key: Local<Name>, info: Ptr<PropertyCallbackInfo<Integer>>) -> Intercepted {
        let context = Self::get_instance(info.data_v2::<{ PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>());
        context.m().query_count = context.query_count.wrapping_add(1);
        let result = context.dyn_query(key);
        if !result.base.is_empty() {
            Ptr::to(&mut info.get_return_value()).set_non_empty(result);
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn get_instance(data: Local<Data>) -> Ptr<Self> {
        let value = Local::<External>::cast_data(data).value(DECLARATION_CONTEXT_TAG);
        value.cast()
    }

    pub unsafe fn get(&self, key: Local<Name>) -> Local<Value> { Local::new() }

    pub unsafe fn set(&self, key: Local<Name>, value: Local<Value>) -> Maybe<bool> { nothing::<bool>() }

    pub unsafe fn query(&self, key: Local<Name>) -> Local<Integer> { Local::new() }
}

/// Test global declaration of a property the interceptor doesn't know
/// about and doesn't handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestUnknownTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestUnknownTest, base: TestWithIsolate);

impl DeclsTestUnknownTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::scoped!(DeclarationContext, context = DeclarationContext::new());
            context.check(
                c"var x; x".p(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
        }
        {
            rt::scoped!(DeclarationContext, context = DeclarationContext::new());
            context.check(
                c"var x = 0; x".p(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 0)),
            );
        }
        rt::scoped!(DeclarationContext, context = DeclarationContext::new());
        context.check(c"function x() { }; x".p(), /* access */ 1, 1, 1, Expectations::EXPECT_RESULT, Local::new());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Unknown".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    246,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                246,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                246,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestUnknownTest>(
                    TestFactoryImpl::<DeclsTestUnknownTest>::new_decls_test_unknown_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestUnknownTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_UNKNOWN_TEST_VTABLE));
        // Test global declaration of a property the interceptor doesn't know
        // about and doesn't handle.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestUnknownTestVtable {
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
pub struct AbsentPropertyContext {
    pub base: DeclarationContext,
}

rt::derives!(AbsentPropertyContext, base: DeclarationContext);

impl AbsentPropertyContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.vptr = Ptr::new(rt::table!(ABSENT_PROPERTY_CONTEXT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeclarationContext::destroy(self); }

    #[inline]
    pub unsafe fn query(&self, key: Local<Name>) -> Local<Integer> { Local::new() }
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
    unsafe fn destroy(this: *mut AbsentPropertyContext) { AbsentPropertyContext::destroy(&*this) }
}

pub static ABSENT_PROPERTY_CONTEXT_VTABLE: rt::Const<(rt::VTable<AbsentPropertyContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AbsentPropertyContextVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get(rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).set(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { (*p0).query(rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).post_initialize_context(rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get_holder(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestAbsentTest, base: TestWithIsolate);

impl DeclsTestAbsentTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            context.check(
                c"var x; x".p(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
        }
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            context.check(
                c"var x = 0; x".p(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 0)),
            );
        }
        {
            rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
            context.check(
                c"function x() { }; x".p(),
                /* access */ 1,
                1,
                1,
                Expectations::EXPECT_RESULT,
                Local::new(),
            );
        }
        rt::scoped!(AbsentPropertyContext, context = AbsentPropertyContext::new());
        context.check(
            c"if (false) { var x = 0 }; x".p(),
            /* access */ 1,
            0,
            0,
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
    }
}

pub static DECLS_TEST_ABSENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_absent_test_test_info() {
    *DECLS_TEST_ABSENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Absent".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    279,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                279,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                279,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestAbsentTest>(
                    TestFactoryImpl::<DeclsTestAbsentTest>::new_decls_test_absent_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestAbsentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_ABSENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestAbsentTestVtable {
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
pub struct AppearingPropertyContext {
    pub vptr: Ptr<rt::Table>,
    pub isolate: Ptr<Isolate>,
    pub is_initialized: bool,
    pub context: Persistent<Context>,
    pub get_count: i32,
    pub set_count: i32,
    pub query_count: i32,
    pub state: AppearingPropertyContextState,
}

impl AppearingPropertyContext {
    #[inline]
    pub unsafe fn destroy(&self) { DeclarationContext::destroy(self); }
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
            vptr: Ptr::null(),
            isolate: Ptr::null(),
            is_initialized: false,
            context: rt::room!(Persistent<Context>),
            get_count: 0,
            set_count: 0,
            query_count: 0,
            state: AppearingPropertyContextState::DECLARE,
        };
        *this.p().cast::<DeclarationContext>().m() = DeclarationContext::new();
        this.vptr = Ptr::new(rt::table!(APPEARING_PROPERTY_CONTEXT_VTABLE));
        this.state = AppearingPropertyContextState::DECLARE;
        this
    }

    #[inline]
    pub unsafe fn query(&self, key: Local<Name>) -> Local<Integer> {
        match self.state {
            AppearingPropertyContextState::DECLARE => {
                // Force declaration by returning that the
                // property is absent.
                self.m().state = AppearingPropertyContextState::INITIALIZE_IF_ASSIGN;
                return Local::new();
            }
            AppearingPropertyContextState::INITIALIZE_IF_ASSIGN => {
                // Return that the property is present so we only get the
                // setter called when initializing with a value.
                self.m().state = AppearingPropertyContextState::UNKNOWN;
                return Integer::make(self.isolate(), NONE as i32);
            }
            _ => {
                check!(matches!(self.state, AppearingPropertyContextState::UNKNOWN), c"state_ == UNKNOWN");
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
    unsafe fn destroy(this: *mut AppearingPropertyContext) { AppearingPropertyContext::destroy(&*this) }
}

pub static APPEARING_PROPERTY_CONTEXT_VTABLE: rt::Const<(rt::VTable<AppearingPropertyContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AppearingPropertyContextVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get(rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).set(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { (*p0).query(rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).post_initialize_context(rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get_holder(rt::same_bytes(p1)) },
        },
    },));

rt::derives!(AppearingPropertyContext as DeclarationContext);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAppearingTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestAppearingTest, base: TestWithIsolate);

impl DeclsTestAppearingTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
            context.check(
                c"var x; x".p(),
                /* access */ 1,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
        }
        {
            rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
            context.check(
                c"var x = 0; x".p(),
                /* access */ 1,
                /* initialization */ 1,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 0)),
            );
        }
        rt::scoped!(AppearingPropertyContext, context = AppearingPropertyContext::new());
        context.check(c"function x() { }; x".p(), /* access */ 1, 1, 1, Expectations::EXPECT_RESULT, Local::new());
    }
}

pub static DECLS_TEST_APPEARING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_appearing_test_test_info() {
    *DECLS_TEST_APPEARING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Appearing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    343,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                343,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                343,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestAppearingTest>(TestFactoryImpl::<
                    DeclsTestAppearingTest,
                >::new_decls_test_appearing_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestAppearingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_APPEARING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestAppearingTestVtable {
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
pub struct ExistsInPrototypeContext {
    pub base: DeclarationContext,
}

rt::derives!(ExistsInPrototypeContext, base: DeclarationContext);

impl ExistsInPrototypeContext {
    #[inline]
    pub unsafe fn destroy(&self) { DeclarationContext::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        let made = DeclarationContext::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(DeclarationContext, query_count) + size_of::<i32>(),
        );
        self.m().vptr = Ptr::new(rt::table!(EXISTS_IN_PROTOTYPE_CONTEXT_VTABLE));
        self.initialize_if_needed();
    }

    #[inline]
    pub unsafe fn query(&self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property exists in the prototype object.
        Integer::make(self.isolate(), NONE as i32)
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn get_holder(&self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        function.prototype_template()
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
    unsafe fn destroy(this: *mut ExistsInPrototypeContext) { ExistsInPrototypeContext::destroy(&*this) }
}

pub static EXISTS_IN_PROTOTYPE_CONTEXT_VTABLE: rt::Const<(rt::VTable<ExistsInPrototypeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ExistsInPrototypeContextVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get(rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).set(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { (*p0).query(rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).post_initialize_context(rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { (*p0).get_holder(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestExistsInPrototypeTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestExistsInPrototypeTest, base: TestWithIsolate);

impl DeclsTestExistsInPrototypeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Sanity check to make sure that the holder of the interceptor
        // really is the prototype object.
        {
            rt::object!(context = ExistsInPrototypeContext::construct());
            context.check(
                c"this.x = 87; this.x".p(),
                0,
                0,
                1,
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 87)),
            );
        }
        {
            rt::object!(context = ExistsInPrototypeContext::construct());
            context.check(
                c"var x; x".p(),
                0,
                0,
                0,
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
        }
        rt::object!(context = ExistsInPrototypeContext::construct());
        context.check(
            c"var x = 0; x".p(),
            0,
            0,
            0,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 0)),
        );
    }
}

pub static DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_exists_in_prototype_test_test_info() {
    *DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ExistsInPrototype".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    385,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                385,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                385,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestExistsInPrototypeTest>(
                    TestFactoryImpl::<DeclsTestExistsInPrototypeTest>::new_decls_test_exists_in_prototype_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestExistsInPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_EXISTS_IN_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestExistsInPrototypeTestVtable {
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
pub struct AbsentInPrototypeContext {
    pub base: DeclarationContext,
}

rt::derives!(AbsentInPrototypeContext, base: DeclarationContext);

impl AbsentInPrototypeContext {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: DeclarationContext::new() };
        this.vptr = Ptr::new(rt::table!(ABSENT_IN_PROTOTYPE_CONTEXT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeclarationContext::destroy(self); }

    #[inline]
    pub unsafe fn query(&self, key: Local<Name>) -> Local<Integer> {
        // Let it seem that the property is absent in the prototype object.
        Local::new()
    }

    /// Use the prototype as the holder for the interceptors.
    #[inline]
    pub unsafe fn get_holder(&self, function: Local<FunctionTemplate>) -> Local<ObjectTemplate> {
        function.prototype_template()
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
    unsafe fn destroy(this: *mut AbsentInPrototypeContext) { AbsentInPrototypeContext::destroy(&*this) }
}

pub static ABSENT_IN_PROTOTYPE_CONTEXT_VTABLE: rt::Const<(rt::VTable<AbsentInPrototypeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AbsentInPrototypeContextVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get: |p0, p1| unsafe { Ptr::new(p0 as *mut DeclarationContext).get(rt::same_bytes(p1)) },
            set: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).set(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            query: |p0, p1| unsafe { (*p0).query(rt::same_bytes(p1)) },
            post_initialize_context: |p0, p1| unsafe {
                Ptr::new(p0 as *mut DeclarationContext).post_initialize_context(rt::same_bytes(p1))
            },
            get_holder: |p0, p1| unsafe { (*p0).get_holder(rt::same_bytes(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestAbsentInPrototypeTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestAbsentInPrototypeTest, base: TestWithIsolate);

impl DeclsTestAbsentInPrototypeTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::scoped!(AbsentInPrototypeContext, context = AbsentInPrototypeContext::new());
        context.check(
            c"if (false) { var x = 0; }; x".p(),
            0,
            0,
            0,
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
    }
}

pub static DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_absent_in_prototype_test_test_info() {
    *DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AbsentInPrototype".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    421,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                421,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                421,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestAbsentInPrototypeTest>(
                    TestFactoryImpl::<DeclsTestAbsentInPrototypeTest>::new_decls_test_absent_in_prototype_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestAbsentInPrototypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_ABSENT_IN_PROTOTYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestAbsentInPrototypeTestVtable {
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
pub struct SimpleContext {
    pub handle_scope: HandleScope,
    pub context: Local<Context>,
}

impl SimpleContext {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().handle_scope = HandleScope::new(Isolate::get_current());
        self.m().context = Context::make(
            Isolate::get_current(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context.enter();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.context.exit();
        self.handle_scope.destroy();
    }

    #[inline]
    pub unsafe fn check(&self, source: Ptr<i8>, expectations: Expectations, value: Local<Value>) {
        let isolate = Isolate::get_current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(catcher = TryCatch::construct(isolate));
        catcher.set_verbose(true);
        let script = Script::compile(
            self.context,
            Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked(),
            Ptr::null(),
        );
        if matches!(expectations, Expectations::EXPECT_ERROR) {
            check!(script.is_empty(), c"script.IsEmpty()");
            return;
        }
        check!(!script.is_empty(), c"!script.IsEmpty()");
        let result = script.to_local_checked().run(self.context);
        if matches!(expectations, Expectations::EXPECT_RESULT) {
            check!(!catcher.has_caught(), c"!catcher.HasCaught()");
            if !value.base.is_empty() {
                check!(
                    Ptr::to(&mut value.equals(self.context, result.to_local_checked())).from_just_move(),
                    c"value->Equals(context_, result.ToLocalChecked()).FromJust()"
                );
            }
        } else {
            check!(matches!(expectations, Expectations::EXPECT_EXCEPTION), c"expectations == EXPECT_EXCEPTION");
            check!(catcher.has_caught(), c"catcher.HasCaught()");
            if !value.base.is_empty() {
                check!(
                    Ptr::to(&mut value.equals(self.context, catcher.exception())).from_just_move(),
                    c"value->Equals(context_, catcher.Exception()).FromJust()"
                );
            }
        }
    }
}

impl rt::Destroy for SimpleContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut SimpleContext) { SimpleContext::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclsTestCrossScriptReferencesTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptReferencesTest, base: TestWithIsolate);

impl DeclsTestCrossScriptReferencesTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"var x = 1; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(
            c"var x = 2; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 2)),
        );
        context.check(
            c"x = 5; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 5)),
        );
        context.check(
            c"var x = 6; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 6)),
        );
        context.check(
            c"this.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 6)),
        );
        context.check(
            c"function x() { return 7 }; x()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 7)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CrossScriptReferences".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    474,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                474,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                474,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptReferencesTest>(
                    TestFactoryImpl::<DeclsTestCrossScriptReferencesTest>::new_decls_test_cross_script_references_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestCrossScriptReferencesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_REFERENCES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptReferencesTestVtable {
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
pub struct DeclsTestCrossScriptReferencesSimpleTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptReferencesSimpleTest, base: TestWithIsolate);

impl DeclsTestCrossScriptReferencesSimpleTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.use_strict.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"let x = 1; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"let x = 5; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_simple_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptReferences_Simple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 489)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 489), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 489), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptReferencesSimpleTest>(TestFactoryImpl::<DeclsTestCrossScriptReferencesSimpleTest>::new_decls_test_cross_script_references_simple_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptReferencesSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptReferencesSimpleTestVtable {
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
pub struct DeclsTestCrossScriptReferencesSimple2Test {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptReferencesSimple2Test, base: TestWithIsolate);

impl DeclsTestCrossScriptReferencesSimple2Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.use_strict.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        for k in 0..100i32 {
            rt::object!(context = SimpleContext::construct());
            let cond = k % 2 == 0;
            if cond {
                context.check(
                    c"let x = 1; x".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                );
                context.check(
                    c"let z = 4; z".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 4)),
                );
            } else {
                context.check(
                    c"let z = 1; z".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                );
                context.check(
                    c"let x = 4; x".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 4)),
                );
            }
            context.check(
                c"let y = 2; x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), if cond { 1 } else { 4 })),
            );
        }
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_simple2_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptReferences_Simple2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 501), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptReferencesSimple2Test>(TestFactoryImpl::<DeclsTestCrossScriptReferencesSimple2Test>::new_decls_test_cross_script_references_simple2_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptReferencesSimple2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_REFERENCES_SIMPLE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptReferencesSimple2TestVtable {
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
pub struct DeclsTestCrossScriptReferencesHarmonyTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptReferencesHarmonyTest, base: TestWithIsolate);

impl DeclsTestCrossScriptReferencesHarmonyTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        // Check that simple cross-script global scope access works.
        let mut decs: [Ptr<i8>; 9] = [
            c"'use strict'; var x = 1; x".p(),
            c"x".p(),
            c"'use strict'; function x() { return 1 }; x()".p(),
            c"x()".p(),
            c"'use strict'; let x = 1; x".p(),
            c"x".p(),
            c"'use strict'; const x = 1; x".p(),
            c"x".p(),
            Ptr::null(),
        ];
        let mut i: i32 = 0;
        while !(*decs.p().cast::<Ptr<i8>>().offset(i as isize)).is_null() {
            {
                rt::object!(context = SimpleContext::construct());
                context.check(
                    *decs.p().cast::<Ptr<i8>>().offset(i as isize),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                );
                context.check(
                    *decs.p().cast::<Ptr<i8>>().offset(i.wrapping_add(1) as isize),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                );
            }
            i = i.wrapping_add(2);
        }
        // Check that cross-script global scope access works with late declarations.
        {
            rt::object!(context = SimpleContext::construct());
            context.check(
                /* dynamic lookup */ c"function d0() { return x0 }".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
            context.check(
                c"this.x0 = -1;d0()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), -1)),
            );
            context.check(c"'use strict';function f0() { let y = 10; return x0 + y }function g0() { let y = 10; return eval('x0 + y') }function h0() { let y = 10; return (1,eval)('x0') + y }x0 + f0() + g0() + h0()".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 26)));
            context.check(c"'use strict';let x1 = 1;function f1() { let y = 10; return x1 + y }function g1() { let y = 10; return eval('x1 + y') }function h1() { let y = 10; return (1,eval)('x1') + y }function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}function j1() { let y = 10; return eval('x2 + y') }function k1() { let y = 10; return (1,eval)('x2') + y }function cl() {   let y = 10;   return {     f: function(){ return x1 + y },    g: function(){ return eval('x1 + y') },    h: function(){ return (1,eval)('x1') + y },    i: function(){      return (typeof x2 == 'undefined' ? 0 : 2) + y    },    j: function(){ return eval('x2 + y') },    k: function(){ return (1,eval)('x2') + y },  }}let o = cl();x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 36)));
            context.check(
                c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
            context.check(
                c"o.f() + o.g() + o.h();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 33)),
            );
            context.check(
                c"i1() + o.i();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 20)),
            );
            context.check(c"'use strict';let x2 = 2;function f2() { let y = 20; return x2 + y }function g2() { let y = 20; return eval('x2 + y') }function h2() { let y = 20; return (1,eval)('x2') + y }function i2() { let y = 20; return x1 + y }function j2() { let y = 20; return eval('x1 + y') }function k2() { let y = 20; return (1,eval)('x1') + y }x2 + eval('x2') + (1,eval)('x2') + f2() + g2() + h2();".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 72)));
            context.check(
                c"x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
            context.check(
                c"i1() + j1() + k1();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
            context.check(
                c"i2() + j2() + k2();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 63)),
            );
            context.check(
                c"o.f() + o.g() + o.h();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 33)),
            );
            context.check(
                c"o.i() + o.j() + o.k();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
            context.check(
                c"i1() + o.i();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 24)),
            );
            context.check(
                c"'use strict';let x0 = 100;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 730)),
            );
            context.check(
                c"x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 730)),
            );
            context.check(
                c"delete this.x0;x0 + eval('x0') + (1,eval)('x0') +     d0() + f0() + g0() + h0();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 730)),
            );
            context.check(
                c"this.x1 = 666;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
            context.check(
                c"delete this.x1;x1 + eval('x1') + (1,eval)('x1') + f1() + g1() + h1();".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 36)),
            );
        }
        // Check that caching does respect scopes.
        rt::object!(context = SimpleContext::construct());
        let script1 = c"(function(){ return y1 })()".p();
        let script2 = c"(function(){ return y2 })()".p();
        context.check(script1, Expectations::EXPECT_EXCEPTION, Local::new());
        context.check(
            c"this.y1 = 1; this.y2 = 2; 0;".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 0)),
        );
        context.check(
            script1,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(
            c"'use strict'; let y1 = 3; 0;".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 0)),
        );
        context.check(
            script1,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 3)),
        );
        context.check(
            c"y1 = 4;".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 4)),
        );
        context.check(
            script1,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 4)),
        );
        context.check(
            script2,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 2)),
        );
        context.check(
            c"'use strict'; let y2 = 5; 0;".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 0)),
        );
        context.check(
            script1,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 4)),
        );
        context.check(
            script2,
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 5)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_harmony_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptReferencesHarmony".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 521)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 521), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 521), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptReferencesHarmonyTest>(TestFactoryImpl::<DeclsTestCrossScriptReferencesHarmonyTest>::new_decls_test_cross_script_references_harmony_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptReferencesHarmonyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptReferencesHarmonyTestVtable {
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
pub struct DeclsTestCrossScriptReferencesHarmonyRegressTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptReferencesHarmonyRegressTest, base: TestWithIsolate);

impl DeclsTestCrossScriptReferencesHarmonyRegressTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"'use strict';function i1() {   let y = 10; return (typeof x2 === 'undefined' ? 0 : 2) + y}i1();i1();".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 10)),
        );
        context.check(
            c"'use strict';let x2 = 2; i1();".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 12)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_references_harmony_regress_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptReferencesHarmonyRegress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 663)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 663), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 663), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptReferencesHarmonyRegressTest>(TestFactoryImpl::<DeclsTestCrossScriptReferencesHarmonyRegressTest>::new_decls_test_cross_script_references_harmony_regress_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptReferencesHarmonyRegressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_REFERENCES_HARMONY_REGRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptReferencesHarmonyRegressTestVtable {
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
pub struct DeclsTestGlobalLexicalOSRTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestGlobalLexicalOSRTest, base: TestWithIsolate);

impl DeclsTestGlobalLexicalOSRTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.use_strict.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"'use strict';let x = 1; x;".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"'use strict';let y = 2*x;++x;let z = 0;const limit = 100000;for (var i = 0; i < limit; ++i) {  z += x + y;}z;".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 400000)));
    }
}

pub static DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_global_lexical_osr_test_test_info() {
    *DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GlobalLexicalOSR".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    680,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                680,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                680,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestGlobalLexicalOSRTest>(
                    TestFactoryImpl::<DeclsTestGlobalLexicalOSRTest>::new_decls_test_global_lexical_osr_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestGlobalLexicalOSRTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_GLOBAL_LEXICAL_OSR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestGlobalLexicalOSRTestVtable {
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
pub struct DeclsTestCrossScriptConflictsTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptConflictsTest, base: TestWithIsolate);

impl DeclsTestCrossScriptConflictsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.use_strict.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let mut firsts: [Ptr<i8>; 5] = [
            c"var x = 1; x".p(),
            c"function x() { return 1 }; x()".p(),
            c"let x = 1; x".p(),
            c"const x = 1; x".p(),
            Ptr::null(),
        ];
        let mut seconds: [Ptr<i8>; 5] = [
            c"var x = 2; x".p(),
            c"function x() { return 2 }; x()".p(),
            c"let x = 2; x".p(),
            c"const x = 2; x".p(),
            Ptr::null(),
        ];
        let mut i: i32 = 0;
        while !(*firsts.p().cast::<Ptr<i8>>().offset(i as isize)).is_null() {
            let mut j: i32 = 0;
            while !(*seconds.p().cast::<Ptr<i8>>().offset(j as isize)).is_null() {
                {
                    rt::object!(context = SimpleContext::construct());
                    context.check(
                        *firsts.p().cast::<Ptr<i8>>().offset(i as isize),
                        Expectations::EXPECT_RESULT,
                        Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                    );
                    let success_case = i < 2 && j < 2;
                    let mut success_result = Local::<Value>::new();
                    if success_case {
                        success_result = Local::<Value>::from_local_number(Number::make_i32(self.isolate(), 2));
                    }
                    context.check(
                        *seconds.p().cast::<Ptr<i8>>().offset(j as isize),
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

pub static DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_conflicts_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CrossScriptConflicts".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    703,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                703,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                703,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptConflictsTest>(
                    TestFactoryImpl::<DeclsTestCrossScriptConflictsTest>::new_decls_test_cross_script_conflicts_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestCrossScriptConflictsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_CONFLICTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptConflictsTestVtable {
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
pub struct DeclsTestCrossScriptDynamicLookupTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptDynamicLookupTest, base: TestWithIsolate);

impl DeclsTestCrossScriptDynamicLookupTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        let undefined_string = String::new_from_utf8_literal_with_type::<10, 10>(
            self.isolate(),
            Ptr::new(rt::literal(b"undefined\0")),
            NewStringType::Internalized,
        );
        let number_string = String::new_from_utf8_literal_with_type::<7, 7>(
            self.isolate(),
            Ptr::new(rt::literal(b"number\0")),
            NewStringType::Internalized,
        );
        context.check(c"function f(o) { with(o) { return x; } }function g(o) { with(o) { x = 15; } }function h(o) { with(o) { return typeof x; } }".p(), Expectations::EXPECT_RESULT, Local::from_local_primitive(undefined(self.isolate())));
        context.check(c"h({})".p(), Expectations::EXPECT_RESULT, Local::from_local(undefined_string));
        context.check(
            c"'use strict';let x = 1;f({})".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(
            c"'use strict';g({});0".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 0)),
        );
        context.check(
            c"f({})".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(c"h({})".p(), Expectations::EXPECT_RESULT, Local::from_local(number_string));
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_dynamic_lookup_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptDynamicLookup".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 727)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 727), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 727), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptDynamicLookupTest>(TestFactoryImpl::<DeclsTestCrossScriptDynamicLookupTest>::new_decls_test_cross_script_dynamic_lookup_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptDynamicLookupTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_DYNAMIC_LOOKUP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptDynamicLookupTestVtable {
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
pub struct DeclsTestCrossScriptGlobalTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptGlobalTest, base: TestWithIsolate);

impl DeclsTestCrossScriptGlobalTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"var global = this;global.x = 255;x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 255)),
        );
        context.check(
            c"'use strict';let x = 1;global.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 255)),
        );
        context.check(
            c"global.x = 15; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(
            c"x = 221; global.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(
            c"z = 15;function f() { return z; };for (var k = 0; k < 3; k++) { f(); }f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(
            c"'use strict';let z = 5; f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 5)),
        );
        context.check(
            c"function f() { konst = 10; return konst; };f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 10)),
        );
        context.check(c"'use strict';const konst = 255;f()".p(), Expectations::EXPECT_EXCEPTION, Local::new());
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_global_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CrossScriptGlobal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    757,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                757,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                757,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptGlobalTest>(
                    TestFactoryImpl::<DeclsTestCrossScriptGlobalTest>::new_decls_test_cross_script_global_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestCrossScriptGlobalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_GLOBAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestCrossScriptGlobalTestVtable {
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
pub struct DeclsTestCrossScriptStaticLookupUndeclaredTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptStaticLookupUndeclaredTest, base: TestWithIsolate);

impl DeclsTestCrossScriptStaticLookupUndeclaredTest {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        let undefined_string = String::new_from_utf8_literal_with_type::<10, 10>(
            self.isolate(),
            Ptr::new(rt::literal(b"undefined\0")),
            NewStringType::Internalized,
        );
        let number_string = String::new_from_utf8_literal_with_type::<7, 7>(
            self.isolate(),
            Ptr::new(rt::literal(b"number\0")),
            NewStringType::Internalized,
        );
        context.check(
            c"function f(o) { return x; }function g(v) { x = v; }function h(o) { return typeof x; }".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
        context.check(c"h({})".p(), Expectations::EXPECT_RESULT, Local::from_local(undefined_string));
        context.check(
            c"'use strict';let x = 1;f({})".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(
            c"'use strict';g(15);x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(c"h({})".p(), Expectations::EXPECT_RESULT, Local::from_local(number_string));
        context.check(
            c"f({})".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(c"h({})".p(), Expectations::EXPECT_RESULT, Local::from_local(number_string));
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_static_lookup_undeclared_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptStaticLookupUndeclared".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 797)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 797), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 797), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptStaticLookupUndeclaredTest>(TestFactoryImpl::<DeclsTestCrossScriptStaticLookupUndeclaredTest>::new_decls_test_cross_script_static_lookup_undeclared_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptStaticLookupUndeclaredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_STATIC_LOOKUP_UNDECLARED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptStaticLookupUndeclaredTestVtable {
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
pub struct DeclsTestCrossScriptLoadICsTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptLoadICsTest, base: TestWithIsolate);

impl DeclsTestCrossScriptLoadICsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::object!(context = SimpleContext::construct());
            context.check(c"x = 15;function f() { return x; };function g() { return x; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f()".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 15)));
            context.check(
                c"'use strict';let x = 5;f()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 5)),
            );
            for _ in 0..3i32 {
                context.check(
                    c"g()".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 5)),
                );
            }
            for _ in 0..3i32 {
                context.check(
                    c"f()".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 5)),
                );
            }
            context.check(
                c"%OptimizeFunctionOnNextCall(g); g()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 5)),
            );
            context.check(
                c"%OptimizeFunctionOnNextCall(f); f()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 5)),
            );
        }
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"x = 15;function f() { return x; }%PrepareFunctionForOptimization(f);f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        for _ in 0..3i32 {
            context.check(
                c"f()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 15)),
            );
        }
        context.check(
            c"%OptimizeFunctionOnNextCall(f); f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 15)),
        );
        context.check(
            c"'use strict';let x = 5;%PrepareFunctionForOptimization(f);f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 5)),
        );
        for _ in 0..3i32 {
            context.check(
                c"f()".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 5)),
            );
        }
        context.check(
            c"%OptimizeFunctionOnNextCall(f); f()".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 5)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_load_ics_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CrossScriptLoadICs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    828,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                828,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                828,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptLoadICsTest>(
                    TestFactoryImpl::<DeclsTestCrossScriptLoadICsTest>::new_decls_test_cross_script_load_ics_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestCrossScriptLoadICsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_LOAD_ICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptLoadICsTestVtable {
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
pub struct DeclsTestCrossScriptStoreICsTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptStoreICsTest, base: TestWithIsolate);

impl DeclsTestCrossScriptStoreICsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::object!(context = SimpleContext::construct());
            context.check(c"var global = this;x = 15;function f(v) { x = v; };function g(v) { x = v; };%PrepareFunctionForOptimization(f);%PrepareFunctionForOptimization(g);f(10); x".p(), Expectations::EXPECT_RESULT, Local::from_local_number(Number::make_i32(self.isolate(), 10)));
            context.check(
                c"'use strict';let x = 5;f(7); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 7)),
            );
            context.check(
                c"global.x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 10)),
            );
            for _ in 0..3i32 {
                context.check(
                    c"g(31); x".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 31)),
                );
            }
            context.check(
                c"global.x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 10)),
            );
            for _ in 0..3i32 {
                context.check(
                    c"f(32); x".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 32)),
                );
            }
            context.check(
                c"global.x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 10)),
            );
            context.check(
                c"%OptimizeFunctionOnNextCall(g); g(18); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 18)),
            );
            context.check(
                c"global.x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 10)),
            );
            context.check(
                c"%OptimizeFunctionOnNextCall(f); f(33); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 33)),
            );
            context.check(
                c"global.x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 10)),
            );
        }
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"var global = this;x = 15;function f(v) { x = v; };%PrepareFunctionForOptimization(f);f(10); x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 10)),
        );
        for _ in 0..3i32 {
            context.check(
                c"f(18); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 18)),
            );
        }
        context.check(
            c"%OptimizeFunctionOnNextCall(f); f(20); x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 20)),
        );
        context.check(
            c"'use strict';let x = 5;f(8); x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 8)),
        );
        context.check(
            c"global.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 20)),
        );
        for _ in 0..3i32 {
            context.check(
                c"f(13); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 13)),
            );
        }
        context.check(
            c"global.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 20)),
        );
        context.check(
            c"%PrepareFunctionForOptimization(f);%OptimizeFunctionOnNextCall(f); f(41); x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 41)),
        );
        context.check(
            c"global.x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 20)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_store_ics_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CrossScriptStoreICs".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    886,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                886,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                886,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptStoreICsTest>(
                    TestFactoryImpl::<DeclsTestCrossScriptStoreICsTest>::new_decls_test_cross_script_store_ics_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestCrossScriptStoreICsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_STORE_ICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptStoreICsTestVtable {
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
pub struct DeclsTestCrossScriptAssignmentToConstTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestCrossScriptAssignmentToConstTest, base: TestWithIsolate);

impl DeclsTestCrossScriptAssignmentToConstTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"function f() { x = 27; }".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
        context.check(
            c"'use strict';const x = 1; x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"%PrepareFunctionForOptimization(f);f();".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        context.check(
            c"x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"f();".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        context.check(
            c"x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"%OptimizeFunctionOnNextCall(f);f();".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        context.check(
            c"x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
    }
}

pub static DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_cross_script_assignment_to_const_test_test_info() {
    *DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0), c"CrossScriptAssignmentToConst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/parser/decls-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 955), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/parser/decls-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeclsTestCrossScriptAssignmentToConstTest>(TestFactoryImpl::<DeclsTestCrossScriptAssignmentToConstTest>::new_decls_test_cross_script_assignment_to_const_test())).0).release().cast())
    };
}

impl DeclsTestCrossScriptAssignmentToConstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DECLS_TEST_CROSS_SCRIPT_ASSIGNMENT_TO_CONST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
    type_info: ptr::null(),
    slots: DeclsTestCrossScriptAssignmentToConstTestVtable {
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
pub struct DeclsTestRegress425510Test {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestRegress425510Test, base: TestWithIsolate);

impl DeclsTestRegress425510Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(c"'use strict'; o; const o = 10".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        for _ in 0..100i32 {
            context.check(c"o.prototype".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
    }
}

pub static DECLS_TEST_REGRESS425510_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress425510_test_test_info() {
    *DECLS_TEST_REGRESS425510_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress425510".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    976,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                976,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                976,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestRegress425510Test>(
                    TestFactoryImpl::<DeclsTestRegress425510Test>::new_decls_test_regress425510_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestRegress425510Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_REGRESS425510_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestRegress425510TestVtable {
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
pub struct DeclsTestRegress3941Test {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestRegress3941Test, base: TestWithIsolate);

impl DeclsTestRegress3941Test {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::object!(context = SimpleContext::construct());
            context.check(
                c"function f() { x = 1; }".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
            context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
        {
            // Train ICs.
            rt::object!(context = SimpleContext::construct());
            context.check(
                c"function f() { x = 1; }".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
            for _ in 0..4i32 {
                context.check(
                    c"f(); x".p(),
                    Expectations::EXPECT_RESULT,
                    Local::from_local_number(Number::make_i32(self.isolate(), 1)),
                );
            }
            context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
        // Optimize.
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"function f() { x = 1; };%PrepareFunctionForOptimization(f);".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
        for _ in 0..4i32 {
            context.check(
                c"f(); x".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_number(Number::make_i32(self.isolate(), 1)),
            );
        }
        context.check(
            c"%OptimizeFunctionOnNextCall(f); f(); x".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 1)),
        );
        context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
    }
}

pub static DECLS_TEST_REGRESS3941_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress3941_test_test_info() {
    *DECLS_TEST_REGRESS3941_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress3941".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    992,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                992,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                992,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestRegress3941Test>(TestFactoryImpl::<
                    DeclsTestRegress3941Test,
                >::new_decls_test_regress3941_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestRegress3941Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_REGRESS3941_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestRegress3941TestVtable {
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
pub struct DeclsTestRegress3941ReadsTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestRegress3941ReadsTest, base: TestWithIsolate);

impl DeclsTestRegress3941ReadsTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        {
            rt::object!(context = SimpleContext::construct());
            context.check(
                c"function f() { return x; }".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
            context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
        {
            // Train ICs.
            rt::object!(context = SimpleContext::construct());
            context.check(
                c"function f() { return x; }".p(),
                Expectations::EXPECT_RESULT,
                Local::from_local_primitive(undefined(self.isolate())),
            );
            for _ in 0..4i32 {
                context.check(c"f()".p(), Expectations::EXPECT_EXCEPTION, Local::new());
            }
            context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
        // Optimize.
        rt::object!(context = SimpleContext::construct());
        context.check(
            c"function f() { return x; };%PrepareFunctionForOptimization(f);".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
        for _ in 0..4i32 {
            context.check(c"f()".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        }
        context.check(
            c"%OptimizeFunctionOnNextCall(f);".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_primitive(undefined(self.isolate())),
        );
        context.check(c"'use strict'; f(); let x = 2; x".p(), Expectations::EXPECT_EXCEPTION, Local::new());
    }
}

pub static DECLS_TEST_REGRESS3941_READS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_regress3941_reads_test_test_info() {
    *DECLS_TEST_REGRESS3941_READS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Regress3941_Reads".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1032,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1032,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1032,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestRegress3941ReadsTest>(
                    TestFactoryImpl::<DeclsTestRegress3941ReadsTest>::new_decls_test_regress3941_reads_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestRegress3941ReadsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_REGRESS3941_READS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestRegress3941ReadsTestVtable {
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
pub struct DeclsTestTestUsingTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestTestUsingTest, base: TestWithIsolate);

impl DeclsTestTestUsingTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(c"using x = 42;".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"{using await x = 1;}".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"{using \n x = 1;}".p(), Expectations::EXPECT_EXCEPTION, Local::new());
        context.check(c"{using {x} = {x:5};}".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"{for(using x in [1, 2, 3]){\n console.log(x);}}".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(
            c"{for(using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}}".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"{for(using\n x = 0; x < 10 ; x++) {\n console.log(x);}) {}}".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"{var using; \n using = 42;}".p(),
            Expectations::EXPECT_RESULT,
            Local::from_local_number(Number::make_i32(self.isolate(), 42)),
        );
        context.check(c"let label = \"1\"; \n switch (label) { \n case 1: \n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  }".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"let label = \"1\"; \n switch (label) { \n case 1: {\n let y = 2; \nusing x = { \n      value: 1, \n       [Symbol.dispose]() { \n        return 42; \n      } \n    };  } }".p(), Expectations::EXPECT_RESULT, Local::from_local_primitive(undefined(self.isolate())));
    }
}

pub static DECLS_TEST_TEST_USING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_test_using_test_test_info() {
    *DECLS_TEST_TEST_USING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestUsing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1072,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1072,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1072,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestTestUsingTest>(TestFactoryImpl::<
                    DeclsTestTestUsingTest,
                >::new_decls_test_test_using_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestTestUsingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_TEST_USING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestTestUsingTestVtable {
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
pub struct DeclsTestTestAwaitUsingTest {
    pub base: TestWithIsolate,
}

rt::derives!(DeclsTestTestAwaitUsingTest, base: TestWithIsolate);

impl DeclsTestTestAwaitUsingTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::object!(context = SimpleContext::construct());
        context.check(c"await using x = 42;".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"async function f() {await using = 1;} \n f();".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(
            c"async function f() {await using await x = 1;} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {await using {x} = {x:5};} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {for(await using x in [1, 2, 3]){\n console.log(x);}} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {for(await using {x} = {x:5}; x < 10 ; i++) {\n console.log(x);}} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {for(await \n using x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {for(await using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(
            c"async function f() {for(await \n using \n x = 0; x < 10 ; x++) {\n console.log(x);}} \n f();".p(),
            Expectations::EXPECT_ERROR,
            Local::new(),
        );
        context.check(c"class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n } ".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"async function f() { \n  class staticBlockClass { \n  static { \n    await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n  } \n  } } \n  f(); ".p(), Expectations::EXPECT_ERROR, Local::new());
        context.check(c"async function f() {let label = \"1\"; \n switch (label){ \n case 1: \n let y = 2;\n await using x = { \n      value: 1, \n       [Symbol.asyncDispose]() { \n        classStaticBlockBodyValues.push(42); \n      } \n    }; \n }} \n f();".p(), Expectations::EXPECT_ERROR, Local::new());
    }
}

pub static DECLS_TEST_TEST_AWAIT_USING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_decls_test_test_await_using_test_test_info() {
    *DECLS_TEST_TEST_AWAIT_USING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DeclsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestAwaitUsing".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/parser/decls-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1110,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_isolate_scope_mixin(),
            SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1110,
            ),
            SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/parser/decls-unittest.cc".p(),
                1110,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDeclsTestTestAwaitUsingTest>(
                    TestFactoryImpl::<DeclsTestTestAwaitUsingTest>::new_decls_test_test_await_using_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DeclsTestTestAwaitUsingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DECLS_TEST_TEST_AWAIT_USING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        type_info: ptr::null(),
        slots: DeclsTestTestAwaitUsingTestVtable {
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
