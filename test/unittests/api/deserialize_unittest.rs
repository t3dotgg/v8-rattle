// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/deserialize-unittest.cc

use crate::imports::strcmp;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::{Isolate, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Integer, Primitive, String_, String__Utf8Value, Undefined, new_string_type};
use crate::include::v8_script::{
    Module, Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_Source, UnboundScript,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__format::format_functions::{
    basic_format_string_i8_i8_array_ref, basic_format_string_i8_string_view_ref_string, format_i8_array_ref,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2b6f_b2b6f, __Cr_unique_ptr_96d5_c96d5, __Cr_unique_ptr_9973_99973, __Cr_unique_ptr_99e0_a99e0,
    make_unique_T_712, unique_ptr_1663, unique_ptr_1b23, unique_ptr_2028, unique_ptr_2313, unique_ptr_25d4,
    unique_ptr_2636, unique_ptr_2a46, unique_ptr_5d89, unique_ptr_62ef, unique_ptr_63d5, unique_ptr_7350,
    unique_ptr_743f, unique_ptr_845a, unique_ptr_986f, unique_ptr_9be2, unique_ptr_CachedData,
    unique_ptr_ConsumeCodeCacheTask, unique_ptr_a102, unique_ptr_ad3e, unique_ptr_c32b, unique_ptr_d6ec,
    unique_ptr_d7a7, unique_ptr_f167, unique_ptr_f6b2,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_Global_Function, vector_unique_ptr_CachedData, vector_unique_ptr_ConsumeCodeCacheTask,
    vector_unique_ptr_DeserializeThread, vector_unique_ptr_MergeThread,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_Tagged_MaybeObject_ref, CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_b8453, base_CmpEQImpl_T_T_424_f628d, base_CmpEQImpl_T_i32_455_c5fa3,
};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::vector::OneByteVector_usize;
use crate::src::codegen::compilation_cache::CompilationCache;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::copies::base::logging::CmpEQImpl_6299;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, internal_handle_T_Isolate_ptr_72_3c72b};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, Is_SharedFunctionInfo_HeapObject, TryCast_BytecodeArray_732f,
    internal_Cast_T_SourceLocation_520_1bfc1, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_97cd9, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::feedback_vector::FeedbackMetadata;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakFixedArray, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsSeqOneByteString, IsSeqString, IsSlicedString, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::SlicedString;
use crate::src::objects::tagged::{
    MakeWeak, MakeWeakOrSmi_Object, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{MaybeObject, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_cac3;
use crate::test_::unittests::copies::lib::__format::format_functions::format_string_view_ref_string;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_CachedData_0, make_unique_DeserializeThread_0, make_unique_MergeThread_0,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_DeserializeTest, GetTypeId_MergeDeserializedCodeTest,
};
use crate::test_::unittests::heap::heap_utils::{InvokeMajorGC, ManualGCScope};
use crate::test_::unittests::test_utils::{IsolateWrapper, WithDefaultPlatformMixin, kNoCounters};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest {
    pub base: WithDefaultPlatformMixin<Test>,
    pub isolate_: *mut Isolate,
    pub context_: Global<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTest),
    pub SetUp: unsafe fn(*mut DeserializeTest),
    pub TearDown: unsafe fn(*mut DeserializeTest),
    pub TestBody: unsafe fn(*mut DeserializeTest),
    pub Setup: unsafe fn(*mut DeserializeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_VTABLE: rt::Const<(rt::VTable<DeserializeTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_vtable {
        destroy: DeserializeTest::dtor,
        delete: |p0| unsafe {
            DeserializeTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const DeserializeTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = std::ptr::null_mut::<Isolate>();
        (*this).context_ = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const DeserializeTest_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_IsolateAndContextScope {
    pub test_: *mut DeserializeTest,
    pub isolate_wrapper_: IsolateWrapper,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

impl rt::Destroy for DeserializeTest_IsolateAndContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeTest_IsolateAndContextScope) {
        DeserializeTest_IsolateAndContextScope::dtor(this)
    }
}

impl DeserializeTest_IsolateAndContextScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut DeserializeTest) {
        (*this).test_ = test;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, kNoCounters, true);
        (*this).isolate_scope_ = Isolate_Scope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_));
        (*this).handle_scope_ = HandleScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_));
        rt::check!((*test).isolate_.is_null(), V8_Fatal, c"(test->isolate_) == nullptr");
        rt::check!((*test).context_.base.base.IsEmpty(), V8_Fatal, c"test->context_.IsEmpty()");
        (*test).isolate_ = IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_);
        let context = Context::New(
            (*test).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*test).context_.base,
            (*test).isolate_,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*(*this).test_).context_.base,
            (*(*this).test_).isolate_,
        )));
        (*(*this).test_).isolate_ = std::ptr::null_mut::<Isolate>();
        PersistentBase::<Context>::Reset(&raw mut (*(*this).test_).context_.base);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
    }
}

impl DeserializeTest {
    #[inline]
    pub unsafe fn NewString(this: *mut Self, val: *const i8) -> Local<String_> {
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            Self::isolate(this),
            val,
            new_string_type::kNormal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn RunGlobalFunc(this: *mut Self, name: *const i8) -> Local<Value> {
        let func_val = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&Self::context(this)))),
            Self::context(this),
            Local::<Value>::new_T_373::<String_>(Self::NewString(this, name)),
        ));
        rt::check!(
            Value::IsFunction(Local::<Value>::op_arrow(&raw const func_val)),
            V8_Fatal,
            c"func_val->IsFunction()"
        );
        let func = Local::<Function>::v8_Cast_T_416_d5435::<Value>(func_val);
        MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const func),
            Self::context(this),
            Local::<Value>::new_T_373::<Primitive>(Undefined(Self::isolate(this))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ))
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).context_.base, (*this).isolate_)
    }
}

/// Check that deserialization works.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_Deserialize_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_Deserialize_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_Deserialize_Test),
    pub delete: unsafe fn(*mut DeserializeTest_Deserialize_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_Deserialize_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_Deserialize_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_Deserialize_Test),
    pub Setup: unsafe fn(*mut DeserializeTest_Deserialize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_Deserialize_Test_VTABLE: rt::Const<(rt::VTable<DeserializeTest_Deserialize_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeTest_Deserialize_Test_vtable {
            destroy: DeserializeTest_Deserialize_Test::dtor,
            delete: |p0| unsafe {
                DeserializeTest_Deserialize_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DeserializeTest_Deserialize_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DeserializeTest_Deserialize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_Deserialize_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that deserialization works.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let mut source = ScriptCompiler_Source::new(
                source_code,
                unique_ptr_CachedData::release(&raw mut cached_data),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

pub static DeserializeTest_Deserialize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_Deserialize_Test_test_info_() {
    *DeserializeTest_Deserialize_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Deserialize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                84,
            ),
            unique_ptr_1b23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeserializeTest_Deserialize_Test>>(TestFactoryImpl::<
                    DeserializeTest_Deserialize_Test,
                >::internal_new_87cbe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_Deserialize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

/// Check that deserialization with a different script rejects the cache but
/// still works via standard compilation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeRejectsDifferentSource_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeRejectsDifferentSource_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_DeserializeRejectsDifferentSource_Test),
    pub delete: unsafe fn(*mut DeserializeTest_DeserializeRejectsDifferentSource_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_DeserializeRejectsDifferentSource_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_DeserializeRejectsDifferentSource_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_DeserializeRejectsDifferentSource_Test),
    pub Setup: unsafe fn(
        *mut DeserializeTest_DeserializeRejectsDifferentSource_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_DeserializeRejectsDifferentSource_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_DeserializeRejectsDifferentSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_DeserializeRejectsDifferentSource_Test_vtable {
        destroy: DeserializeTest_DeserializeRejectsDifferentSource_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_DeserializeRejectsDifferentSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_DeserializeRejectsDifferentSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_DeserializeRejectsDifferentSource_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_DeserializeRejectsDifferentSource_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that deserialization with a different script rejects the cache but
        // still works via standard compilation.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            // The source hash is based on the source length, so have to make sure that
            // this is different here.
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function bar() { return 142; }".as_ptr());
            let mut source = ScriptCompiler_Source::new(
                source_code,
                unique_ptr_CachedData::release(&raw mut cached_data),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 142),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
        }
    }
}

pub static DeserializeTest_DeserializeRejectsDifferentSource_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_DeserializeRejectsDifferentSource_Test_test_info_() {
    *DeserializeTest_DeserializeRejectsDifferentSource_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f167);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeRejectsDifferentSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_f167::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeserializeTest_DeserializeRejectsDifferentSource_Test>>(
                    TestFactoryImpl::<DeserializeTest_DeserializeRejectsDifferentSource_Test>::internal_new_ff5a4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_DeserializeRejectsDifferentSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThread {
    pub base: Thread,
    pub task_: unique_ptr_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThread_vtable {
    pub destroy: unsafe fn(*mut DeserializeThread),
    pub delete: unsafe fn(*mut DeserializeThread),
    pub Run: unsafe fn(*mut DeserializeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut DeserializeThread),
    pub Dispatch: unsafe fn(*mut DeserializeThread),
}

impl rt::Destroy for DeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeThread) { DeserializeThread::dtor(this) }
}

pub static DeserializeThread_VTABLE: rt::Const<(rt::VTable<DeserializeThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeThread_vtable {
            destroy: DeserializeThread::dtor,
            delete: |p0| unsafe {
                DeserializeThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DeserializeThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl DeserializeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DeserializeThread_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(&raw mut (*this).task_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ConsumeCodeCacheTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"DeserializeThread".as_ptr(), 0));
        (*this).base.vptr = &raw const DeserializeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = unique_ptr_ConsumeCodeCacheTask::new_165(task);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ConsumeCodeCacheTask::Run((*this).task_.op_arrow()); }

    #[inline]
    pub unsafe fn TakeTask(this: *mut Self) -> unique_ptr_ConsumeCodeCacheTask {
        unique_ptr_ConsumeCodeCacheTask::new(&raw mut (*this).task_)
    }
}

/// Check that off-thread deserialization works.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserialize_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserialize_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test),
    pub delete: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test),
    pub Setup: unsafe fn(*mut DeserializeTest_OffThreadDeserialize_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_OffThreadDeserialize_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_OffThreadDeserialize_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_OffThreadDeserialize_Test_vtable {
        destroy: DeserializeTest_OffThreadDeserialize_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_OffThreadDeserialize_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_OffThreadDeserialize_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_OffThreadDeserialize_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_OffThreadDeserialize_Test_VTABLE.0.0.slots as *const rt::Table;
        // Check that off-thread deserialization works.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_CachedData_0(
                        (*cached_data.op_arrow()).data,
                        (*cached_data.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let mut source = ScriptCompiler_Source::new(
                source_code,
                unique_ptr_CachedData::release(&raw mut cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
                ),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

pub static DeserializeTest_OffThreadDeserialize_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_OffThreadDeserialize_Test_test_info_() {
    *DeserializeTest_OffThreadDeserialize_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_96d5_c96d5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OffThreadDeserialize".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        170,
                    );
                    t_2.live()
                },
                GetTypeId_DeserializeTest(),
                SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    170,
                ),
                SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    170,
                ),
                __Cr_unique_ptr_96d5_c96d5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeserializeTest_OffThreadDeserialize_Test>>(
                        TestFactoryImpl::<DeserializeTest_OffThreadDeserialize_Test>::internal_new_695a9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DeserializeTest_OffThreadDeserialize_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

pub unsafe fn LongMagicCommentValue(ret: *mut basic_string<i8>) {
    format_i8_array_ref(
        ret,
        basic_format_string_i8_i8_array_ref {
            __str_: basic_string_view::<i8, char_traits_i8> {
                __data_: c"data:application/json;base64,{:A>2000}".as_ptr(),
                __size_: 38,
                _of: std::marker::PhantomData,
            },
        },
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
}

pub unsafe fn SourceWithLongMagicComments(ret: *mut basic_string<i8>, mut body: basic_string_view<i8, char_traits_i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        format_string_view_ref_string(
            ret,
            basic_format_string_i8_string_view_ref_string {
                __str_: basic_string_view::<i8, char_traits_i8> {
                    __data_: c"{0}\n//# sourceURL={1}\n//# sourceMappingURL={1}\n//# debugId={1}\n".as_ptr(),
                    __size_: 63,
                    _of: std::marker::PhantomData,
                },
                _of: std::marker::PhantomData,
            },
            &raw mut body,
            {
                LongMagicCommentValue(t_1.p());
                t_1.live()
            },
        );
    }
}

/// Compiled scripts have the source map URL magic comment value as a slice of
/// the source (the source URL and debug ID are sequential copies). The code
/// cache contains it as a sequential string, since the slice could not be
/// deserialized off-thread, where the source is not available.
pub unsafe fn CheckLongMagicCommentValues(isolate: *mut Isolate, script: Local<Script>, expect_slices: bool) {
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    let i_script = DirectHandle::<crate::src::objects::script::Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
            SharedFunctionInfo::script(
                Utils::OpenDirectHandle_UnboundScript_ptr(
                    Local::<UnboundScript>::op_deref(&Script::GetUnboundScript(Local::<Script>::op_arrow(
                        &raw const script,
                    ))),
                    false,
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            SourceLocation::CurrentIfDebug(),
        ),
        i_isolate,
    );
    rt::local!(value, basic_string<i8>);
    LongMagicCommentValue(value);
    let _value = rt::guard(value);
    // The source URL and debug ID are always sequential strings.
    let copied_fields: [Tagged_Object; 2] = [
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::script::Script::source_url(
                i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .base
            .base,
        ),
        Tagged_Object::new_TaggedImpl_1_usize(
            crate::src::objects::script::Script::debug_id(
                i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            )
            .base
            .base,
        ),
    ];
    for field in rt::values_in(&raw const copied_fields) {
        rt::check!(IsSeqString(field), V8_Fatal, c"i::IsSeqString(field)");
        rt::check!(
            crate::src::objects::string::String_::IsEqualTo_0_u8(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::string::String_>(
                    field,
                    SourceLocation::CurrentIfDebug()
                )
                .op_arrow(),
                OneByteVector_usize(
                    <basic_string<i8>>::__Cr_data_2ff9e(value),
                    <basic_string<i8>>::__Cr_size_const_a6eef(value)
                )
            ),
            V8_Fatal,
            c"i::Cast<i::String>(field)->IsEqualTo( base::OneByteVector(value.data(), value.size()))"
        );
    }
    let source_mapping_url = crate::src::objects::script::Script::source_mapping_url(
        i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    );
    let _cmp = CmpEQImpl_bool_bool(expect_slices, IsSlicedString(source_mapping_url));
    rt::check!(_cmp, V8_Fatal, c"expect_slices == i::IsSlicedString(source_mapping_url)");
    if expect_slices {
        let _cmp = CmpEQImpl_cac3(
            SlicedString::parent(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<SlicedString>(
                    source_mapping_url,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
            crate::src::objects::script::Script::source(i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"i::Cast<i::SlicedString>(source_mapping_url)->parent() == i_script->source()");
    }
    rt::check!(
        crate::src::objects::string::String_::IsEqualTo_0_u8(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::string::String_>(
                source_mapping_url,
                SourceLocation::CurrentIfDebug()
            )
            .op_arrow(),
            OneByteVector_usize(
                <basic_string<i8>>::__Cr_data_2ff9e(value),
                <basic_string<i8>>::__Cr_size_const_a6eef(value)
            )
        ),
        V8_Fatal,
        c"i::Cast<i::String>(source_mapping_url) ->IsEqualTo(base::OneByteVector(value.data(), value.size()))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeLongMagicComments_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeLongMagicComments_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test),
    pub delete: unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test),
    pub Setup:
        unsafe fn(*mut DeserializeTest_DeserializeLongMagicComments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_DeserializeLongMagicComments_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_DeserializeLongMagicComments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_DeserializeLongMagicComments_Test_vtable {
        destroy: DeserializeTest_DeserializeLongMagicComments_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_DeserializeLongMagicComments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_DeserializeLongMagicComments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_DeserializeLongMagicComments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_DeserializeLongMagicComments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(source_text, basic_string<i8>);
        SourceWithLongMagicComments(
            source_text,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"function foo() { return 42; }".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
        );
        let _source_text = rt::guard(source_text);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            let mut source = ScriptCompiler_Source::new(
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                ),
                unique_ptr_CachedData::release(&raw mut cached_data),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
        }
    }
}

pub static DeserializeTest_DeserializeLongMagicComments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_DeserializeLongMagicComments_Test_test_info_() {
    *DeserializeTest_DeserializeLongMagicComments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a102);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeLongMagicComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_a102::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeserializeTest_DeserializeLongMagicComments_Test>>(
                    TestFactoryImpl::<DeserializeTest_DeserializeLongMagicComments_Test>::internal_new_ebafd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_DeserializeLongMagicComments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeLongMagicComments_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeLongMagicComments_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test),
    pub delete: unsafe fn(*mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test),
    pub Setup: unsafe fn(
        *mut DeserializeTest_OffThreadDeserializeLongMagicComments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_OffThreadDeserializeLongMagicComments_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_OffThreadDeserializeLongMagicComments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_OffThreadDeserializeLongMagicComments_Test_vtable {
        destroy: DeserializeTest_OffThreadDeserializeLongMagicComments_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_OffThreadDeserializeLongMagicComments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_OffThreadDeserializeLongMagicComments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_OffThreadDeserializeLongMagicComments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_OffThreadDeserializeLongMagicComments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(source_text, basic_string<i8>);
        SourceWithLongMagicComments(
            source_text,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"function foo() { return 42; }".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
        );
        let _source_text = rt::guard(source_text);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_CachedData_0(
                        (*cached_data.op_arrow()).data,
                        (*cached_data.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let mut source = ScriptCompiler_Source::new(
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                ),
                unique_ptr_CachedData::release(&raw mut cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
                ),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
        }
    }
}

pub static DeserializeTest_OffThreadDeserializeLongMagicComments_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_OffThreadDeserializeLongMagicComments_Test_test_info_() {
    *DeserializeTest_OffThreadDeserializeLongMagicComments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadDeserializeLongMagicComments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    286,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                286,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                286,
            ),
            unique_ptr_f6b2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeserializeTest_OffThreadDeserializeLongMagicComments_Test>,
                >(TestFactoryImpl::<
                    DeserializeTest_OffThreadDeserializeLongMagicComments_Test,
                >::internal_new_04656());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_OffThreadDeserializeLongMagicComments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test),
    pub delete: unsafe fn(*mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test),
    pub Setup: unsafe fn(
        *mut DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_vtable {
        destroy: DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The source is two-byte, but the magic comment values are one-byte. The
        // values are two-byte slices of the source, but should be cached (and
        // deserialized) as one-byte strings.
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(source_text, basic_string<i8>);
        SourceWithLongMagicComments(
            source_text,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"var s = 'א';\nfunction foo() { return 42; }".as_ptr(),
                __size_: 43,
                _of: std::marker::PhantomData,
            },
        );
        let _source_text = rt::guard(source_text);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            let i_script = DirectHandle::<crate::src::objects::script::Script>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
                    SharedFunctionInfo::script(
                        Utils::OpenDirectHandle_UnboundScript_ptr(
                            Local::<UnboundScript>::op_deref(&Script::GetUnboundScript(Local::<Script>::op_arrow(
                                &raw const script,
                            ))),
                            false,
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                DeserializeTest::isolate(this as *mut DeserializeTest) as *mut crate::src::execution::isolate::Isolate,
            );
            rt::check!(
                crate::src::objects::string::String_::IsTwoByteRepresentation(
                    internal_Cast_T_SourceLocation_520_31341::<
                        internal_Union_e13b5<
                            crate::src::objects::string::String_,
                            crate::src::objects::oddball::Undefined,
                        >,
                        crate::src::objects::string::String_,
                    >(
                        crate::src::objects::script::Script::source(
                            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        ),
                        SourceLocation::CurrentIfDebug()
                    )
                    .op_arrow()
                ),
                V8_Fatal,
                c"i::Cast<i::String>(i_script->source())->IsTwoByteRepresentation()"
            );
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            let mut t_1 = rt::room!([bool; 2]);
            *(&raw mut t_1 as *mut bool) = false;
            *(&raw mut t_1 as *mut bool).add(1) = true;
            let range_1 = initializer_list::<bool> { __begin_: &raw mut t_1 as *const bool, __size_: 2 };
            for off_thread in rt::values(range_1.begin(), range_1.end()) {
                rt::local!(scope, DeserializeTest_IsolateAndContextScope);
                DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
                let _scope_2 = rt::guard(scope);
                let mut data = make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                );
                let _data = rt::guard(&raw mut data);
                let mut task = unique_ptr_ConsumeCodeCacheTask::new_157();
                let _task = rt::guard(&raw mut task);
                if off_thread {
                    rt::local!(deserialize_thread, DeserializeThread);
                    DeserializeThread::ctor(
                        deserialize_thread,
                        ScriptCompiler::StartConsumingCodeCache(
                            DeserializeTest::isolate(this as *mut DeserializeTest),
                            make_unique_CachedData_0(
                                (*cached_data.op_arrow()).data,
                                (*cached_data.op_arrow()).length,
                                ScriptCompiler_CachedData::BufferNotOwned,
                            ),
                        ),
                    );
                    let _deserialize_thread = rt::guard(deserialize_thread);
                    rt::check!(
                        Thread::Start(deserialize_thread as *mut Thread),
                        V8_Fatal,
                        c"deserialize_thread.Start()"
                    );
                    Thread::Join(deserialize_thread as *mut Thread);
                    unique_ptr_ConsumeCodeCacheTask::op_assign_unique_ptr_ConsumeCodeCacheTask_ref(
                        &raw mut task,
                        &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
                    );
                }
                let mut source = ScriptCompiler_Source::new(
                    DeserializeTest::NewString(
                        this as *mut DeserializeTest,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(source_text),
                    ),
                    unique_ptr_CachedData::release(&raw mut data),
                    unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
                );
                let _source = rt::guard(&raw mut source);
                let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                    DeserializeTest::context(this as *mut DeserializeTest),
                    &raw mut source,
                    ScriptCompiler::kConsumeCodeCache,
                    ScriptCompiler::kNoCacheNoReason,
                ));
                rt::check!(
                    !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                    V8_Fatal,
                    c"!source.GetCachedData()->rejected"
                );
                CheckLongMagicCommentValues(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
                let i_script = DirectHandle::<crate::src::objects::script::Script>::internal_new_T_Isolate_ptr_439a9(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
                        SharedFunctionInfo::script(
                            Utils::OpenDirectHandle_UnboundScript_ptr(
                                Local::<UnboundScript>::op_deref(&Script::GetUnboundScript(Local::<Script>::op_arrow(
                                    &raw const script,
                                ))),
                                false,
                            )
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    DeserializeTest::isolate(this as *mut DeserializeTest)
                        as *mut crate::src::execution::isolate::Isolate,
                );
                let fields: [Tagged_Object; 3] = [
                    Tagged_Object::new_TaggedImpl_1_usize(
                        crate::src::objects::script::Script::source_url(
                            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .base
                        .base,
                    ),
                    crate::src::objects::script::Script::source_mapping_url(
                        i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    Tagged_Object::new_TaggedImpl_1_usize(
                        crate::src::objects::script::Script::debug_id(
                            i_script.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .base
                        .base,
                    ),
                ];
                for field in rt::values_in(&raw const fields) {
                    rt::check!(IsSeqOneByteString(field), V8_Fatal, c"i::IsSeqOneByteString(field)");
                }
            }
        }
    }
}

pub static DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_test_info_() {
    *DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_743f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeLongMagicCommentsFromTwoByteSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    324,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                324,
            ),
            unique_ptr_743f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test>,
                >(TestFactoryImpl::<
                    DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test,
                >::internal_new_55bac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_DeserializeLongMagicCommentsFromTwoByteSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeKeepsApiSourceMapURL_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test),
    pub delete: unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test),
    pub Setup:
        unsafe fn(*mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_vtable {
        destroy: DeserializeTest_DeserializeKeepsApiSourceMapURL_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_DeserializeKeepsApiSourceMapURL_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_DeserializeKeepsApiSourceMapURL_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_DeserializeKeepsApiSourceMapURL_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(source_text, basic_string<i8>);
        SourceWithLongMagicComments(
            source_text,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"function foo() { return 42; }".as_ptr(),
                __size_: 29,
                _of: std::marker::PhantomData,
            },
        );
        let _source_text = rt::guard(source_text);
        let compile = DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_TestBody_Lambda { this_: this, source_text };
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let script = DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_TestBody_Lambda::call(
                &raw const compile,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            );
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_TestBody_Lambda::call(
                &raw const compile,
                unique_ptr_CachedData::release(&raw mut cached_data),
            );
        }
    }
}

pub static DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_test_info_() {
    *DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_986f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeserializeKeepsApiSourceMapURL".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    384,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                384,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                384,
            ),
            unique_ptr_986f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DeserializeTest_DeserializeKeepsApiSourceMapURL_Test>>(
                    TestFactoryImpl::<DeserializeTest_DeserializeKeepsApiSourceMapURL_Test>::internal_new_0ffe3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_DeserializeKeepsApiSourceMapURL_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_TestBody_Lambda {
    pub this_: *mut DeserializeTest_DeserializeKeepsApiSourceMapURL_Test,
    pub source_text: *mut basic_string<i8>,
}

impl DeserializeTest_DeserializeKeepsApiSourceMapURL_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, data: *mut ScriptCompiler_CachedData) -> Local<Script> {
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                (*this).this_ as *mut DeserializeTest,
                c"origin.js".as_ptr(),
            )),
            0,
            0,
            false,
            -1,
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                (*this).this_ as *mut DeserializeTest,
                c"api.js.map".as_ptr(),
            )),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            DeserializeTest::NewString(
                (*this).this_ as *mut DeserializeTest,
                <basic_string<i8>>::__Cr_c_str_const_e0295((*this).source_text),
            ),
            origin,
            data,
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _source = rt::guard(&raw mut source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            DeserializeTest::context((*this).this_ as *mut DeserializeTest),
            &raw mut source,
            if !data.is_null() { ScriptCompiler::kConsumeCodeCache } else { ScriptCompiler::kNoCompileOptions },
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            data.is_null() || !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
            V8_Fatal,
            c"!data || !source.GetCachedData()->rejected"
        );
        rt::local!(url, String__Utf8Value);
        String__Utf8Value::ctor(
            url,
            DeserializeTest::isolate((*this).this_ as *mut DeserializeTest),
            UnboundScript::GetSourceMappingURL(Local::<UnboundScript>::op_arrow(&Script::GetUnboundScript(Local::<
                Script,
            >::op_arrow(
                &raw const script,
            )))),
        );
        let _url = rt::guard(url);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(c"api.js.map".as_ptr(), String__Utf8Value::op_deref(url)));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(\"api.js.map\", *url)");
        script
    }
}

/// Check that off-thread deserialization works.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test),
    pub delete: unsafe fn(*mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test),
    pub Setup: unsafe fn(
        *mut DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_vtable {
        destroy: DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Check that off-thread deserialization works.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_CachedData_0(
                        (*cached_data.op_arrow()).data,
                        (*cached_data.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function bar() { return 142; }".as_ptr());
            let mut source = ScriptCompiler_Source::new(
                source_code,
                unique_ptr_CachedData::release(&raw mut cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
                ),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 142),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
        }
    }
}

pub static DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_test_info_() {
    *DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b6f_b2b6f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadDeserializeRejectsDifferentSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    417,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                417,
            ),
            __Cr_unique_ptr_2b6f_b2b6f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test>,
                >(TestFactoryImpl::<
                    DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test,
                >::internal_new_64055());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_OffThreadDeserializeRejectsDifferentSource_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub cached_data_: *mut ScriptCompiler_CachedData,
    pub task_: unique_ptr_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThread_vtable {
    pub destroy: unsafe fn(*mut DeserializeStarterThread),
    pub delete: unsafe fn(*mut DeserializeStarterThread),
    pub Run: unsafe fn(*mut DeserializeStarterThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut DeserializeStarterThread),
    pub Dispatch: unsafe fn(*mut DeserializeStarterThread),
}

impl rt::Destroy for DeserializeStarterThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeStarterThread) { DeserializeStarterThread::dtor(this) }
}

pub static DeserializeStarterThread_VTABLE: rt::Const<(rt::VTable<DeserializeStarterThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeStarterThread_vtable {
            destroy: DeserializeStarterThread::dtor,
            delete: |p0| unsafe {
                DeserializeStarterThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DeserializeStarterThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl DeserializeStarterThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const DeserializeStarterThread_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_ConsumeCodeCacheTask::__Cr_dtor_768c3(&raw mut (*this).task_);
        Thread::dtor(this as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, cached_data: *mut ScriptCompiler_CachedData) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"DeserializeStarterThread".as_ptr(), 0));
        (*this).base.vptr = &raw const DeserializeStarterThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).cached_data_ = cached_data;
        (*this).task_ = unique_ptr_ConsumeCodeCacheTask::new_157();
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCacheOnBackground(
                (*this).isolate_,
                make_unique_CachedData_0(
                    (*(*this).cached_data_).data,
                    (*(*this).cached_data_).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        unique_ptr_ConsumeCodeCacheTask::op_assign_unique_ptr_ConsumeCodeCacheTask_ref(
            &raw mut (*this).task_,
            &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
        );
    }

    #[inline]
    pub unsafe fn TakeTask(this: *mut Self) -> unique_ptr_ConsumeCodeCacheTask {
        unique_ptr_ConsumeCodeCacheTask::new(&raw mut (*this).task_)
    }
}

/// Check that off-thread deserialization started from a background thread works.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_vtable {
    pub destroy: unsafe fn(*mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test),
    pub delete: unsafe fn(*mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test),
    pub SetUp: unsafe fn(*mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test),
    pub TearDown: unsafe fn(*mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test),
    pub TestBody: unsafe fn(*mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test),
    pub Setup: unsafe fn(
        *mut DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_VTABLE: rt::Const<(
    rt::VTable<DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_vtable {
        destroy: DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test::dtor,
        delete: |p0| unsafe {
            DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            &raw const DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Check that off-thread deserialization started from a background thread works.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope = rt::guard(scope);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
            let _scope_2 = rt::guard(scope);
            rt::local!(deserialize_starter_thread, DeserializeStarterThread);
            DeserializeStarterThread::ctor(
                deserialize_starter_thread,
                DeserializeTest::isolate(this as *mut DeserializeTest),
                cached_data.get(),
            );
            let _deserialize_starter_thread = rt::guard(deserialize_starter_thread);
            rt::check!(
                Thread::Start(deserialize_starter_thread as *mut Thread),
                V8_Fatal,
                c"deserialize_starter_thread.Start()"
            );
            // Check that code execution works wille the DeserializeStarterThread
            // staring a ConsumeCodeCacheTask.
            let other_source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function bar() { return 21; }".as_ptr());
            let other_script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                other_source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const other_script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!other_script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 21),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"bar\") == Integer::New(isolate(), 21)");
            Thread::Join(deserialize_starter_thread as *mut Thread);
            let source_code =
                DeserializeTest::NewString(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let mut source = ScriptCompiler_Source::new(
                source_code,
                unique_ptr_CachedData::release(&raw mut cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(
                    &mut rt::scoped(DeserializeStarterThread::TakeTask(deserialize_starter_thread)).0,
                ),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

pub static DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_test_info_() {
    *DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_25d4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OffThreadDeserializeStartedFromBackgroundThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    489,
                );
                t_2.live()
            },
            GetTypeId_DeserializeTest(),
            SuiteApiResolver::<DeserializeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                489,
            ),
            SuiteApiResolver::<DeserializeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                489,
            ),
            unique_ptr_25d4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test>,
                >(TestFactoryImpl::<
                    DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test,
                >::internal_new_477f4());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeserializeTest_OffThreadDeserializeStartedFromBackgroundThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

/// This class is a dynamic wrapper for v8::ScriptOrigin, using v8::Global for
/// its fields, instead of v8::Local. Therefore, it can be used in tests such as
/// the ones below, which explicitly disable conservative stack scanning. In such
/// tests, using v8::ScriptOrigin in configurations where v8::Local is a direct
/// pointer (i.e., with v8_enable_direct_handle=true) would have been incorrect.
/// Without CSS, the GC could miss an object referenced by a v8::Local (if it was
/// not otherwise retained). Or, even if the object was retained, the GC could
/// move it without updating the v8::Local. In both cases, the v8::Local would
/// contain an invalid direct pointer after GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentScriptOrigin {
    pub isolate_: *mut Isolate,
    pub resource_name_: Global<Value>,
}

impl rt::Destroy for PersistentScriptOrigin {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptOrigin) { PersistentScriptOrigin::dtor(this) }
}

impl PersistentScriptOrigin {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, resource_name: Local<Value>) -> Self {
        Self { isolate_: isolate, resource_name_: Global::<Value>::new_Isolate_ptr_T_367(isolate, resource_name) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PersistentBase::<Value>::Reset(&raw mut (*this).resource_name_.base);
        Global::<Value>::dtor(&raw mut (*this).resource_name_);
    }

    #[inline]
    pub unsafe fn AsScriptOrigin(this: *const Self) -> ScriptOrigin {
        rt::local!(v_1, ScriptOrigin);
        ScriptOrigin::ctor(
            v_1,
            PersistentBase::<Value>::Get(&raw const (*this).resource_name_.base, (*this).isolate_),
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
        *v_1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest {
    pub base: DeserializeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest),
    pub Setup: unsafe fn(*mut MergeDeserializedCodeTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_VTABLE: rt::Const<(rt::VTable<MergeDeserializedCodeTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MergeDeserializedCodeTest_vtable {
            destroy: MergeDeserializedCodeTest::dtor,
            delete: |p0| unsafe {
                MergeDeserializedCodeTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DeserializeTest::ctor(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) = &raw const MergeDeserializedCodeTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { DeserializeTest::dtor(this as *mut DeserializeTest); }
}

/// The source code used in these tests.
pub static MergeDeserializedCodeTest_kSourceCode: rt::Const<[i8; 336]> = rt::Const::new(rt::chars(b"\n    // Looks like an IIFE but isn't, to get eagerly parsed:\n    { let captured = 10;\n      var eager = (function () {\n        // Actual IIFE, also eagerly parsed:\n        return (function iife() {\n          return captured, 42;\n        })();\n      });\n      // Lazily parsed:\n      var lazy = function () { return eager(); };\n    }\n  "));

/// Objects from the Script's object graph whose lifetimes and connectedness
/// are useful to track.
pub type MergeDeserializedCodeTest_ScriptObject = u32;
impl MergeDeserializedCodeTest {
    pub const kScript: MergeDeserializedCodeTest_ScriptObject = 0;
    pub const kToplevelSfi: MergeDeserializedCodeTest_ScriptObject = 1;
    pub const kToplevelFunctionData: MergeDeserializedCodeTest_ScriptObject = 2;
    pub const kToplevelFeedbackMetadata: MergeDeserializedCodeTest_ScriptObject = 3;
    pub const kEagerSfi: MergeDeserializedCodeTest_ScriptObject = 4;
    pub const kEagerFunctionData: MergeDeserializedCodeTest_ScriptObject = 5;
    pub const kEagerFeedbackMetadata: MergeDeserializedCodeTest_ScriptObject = 6;
    pub const kIifeSfi: MergeDeserializedCodeTest_ScriptObject = 7;
    pub const kIifeFunctionData: MergeDeserializedCodeTest_ScriptObject = 8;
    pub const kIifeFeedbackMetadata: MergeDeserializedCodeTest_ScriptObject = 9;
    pub const kLazySfi: MergeDeserializedCodeTest_ScriptObject = 10;
    pub const kScriptObjectsCount: MergeDeserializedCodeTest_ScriptObject = 11;
}

pub type MergeDeserializedCodeTest_ScriptObjectFlag = u32;
impl MergeDeserializedCodeTest {
    pub const kNone: MergeDeserializedCodeTest_ScriptObjectFlag = 0;
    pub const kScriptFlag: MergeDeserializedCodeTest_ScriptObjectFlag = (1i32 << Self::kScript as i32) as u32;
    pub const kToplevelSfiFlag: MergeDeserializedCodeTest_ScriptObjectFlag = (1i32 << Self::kToplevelSfi as i32) as u32;
    pub const kToplevelFunctionDataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kToplevelFunctionData as i32) as u32;
    pub const kToplevelFeedbackMetadataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kToplevelFeedbackMetadata as i32) as u32;
    pub const kEagerSfiFlag: MergeDeserializedCodeTest_ScriptObjectFlag = (1i32 << Self::kEagerSfi as i32) as u32;
    pub const kEagerFunctionDataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kEagerFunctionData as i32) as u32;
    pub const kEagerFeedbackMetadataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kEagerFeedbackMetadata as i32) as u32;
    pub const kIifeSfiFlag: MergeDeserializedCodeTest_ScriptObjectFlag = (1i32 << Self::kIifeSfi as i32) as u32;
    pub const kIifeFunctionDataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kIifeFunctionData as i32) as u32;
    pub const kIifeFeedbackMetadataFlag: MergeDeserializedCodeTest_ScriptObjectFlag =
        (1i32 << Self::kIifeFeedbackMetadata as i32) as u32;
    pub const kLazySfiFlag: MergeDeserializedCodeTest_ScriptObjectFlag = (1i32 << Self::kLazySfi as i32) as u32;
    pub const kAllScriptObjects: MergeDeserializedCodeTest_ScriptObjectFlag =
        ((1i32 << Self::kScriptObjectsCount as i32) - 1) as u32;
    pub const kAllCompiledSfis: MergeDeserializedCodeTest_ScriptObjectFlag =
        Self::kToplevelSfiFlag | Self::kEagerSfiFlag | Self::kIifeSfiFlag;
    pub const kAllSfis: MergeDeserializedCodeTest_ScriptObjectFlag = Self::kAllCompiledSfis | Self::kLazySfiFlag;
    pub const kEagerAndLazy: MergeDeserializedCodeTest_ScriptObjectFlag = Self::kLazySfiFlag | Self::kEagerSfiFlag;
    pub const kToplevelEagerAndLazy: MergeDeserializedCodeTest_ScriptObjectFlag =
        Self::kToplevelSfiFlag | Self::kEagerAndLazy;
    pub const kToplevelAndEager: MergeDeserializedCodeTest_ScriptObjectFlag =
        Self::kToplevelSfiFlag | Self::kEagerSfiFlag;

    #[inline]
    pub unsafe fn GetSharedFunctionInfo_Function(
        function_or_script: Local<Function>,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        let i_function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const function_or_script), false),
            SourceLocation::CurrentIfDebug(),
        );
        JSFunction::shared(i_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn GetSharedFunctionInfo_Script(
        function_or_script: Local<Script>,
    ) -> internal_Tagged_c3d49<SharedFunctionInfo> {
        let i_function = internal_Cast_T_SourceLocation_520_cef79::<JSFunction, JSFunction>(
            Utils::v8_OpenDirectHandle_Script_ptr_bool_c5fad(
                Local::<Script>::op_deref(&raw const function_or_script),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        );
        JSFunction::shared(i_function.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn ExtractSharedFunctionInfoData(
        sfi: internal_Tagged_c3d49<SharedFunctionInfo>,
        i_isolate: *mut crate::src::execution::isolate::Isolate,
    ) -> Tagged_Object {
        let data = SharedFunctionInfo::GetTrustedData(sfi.op_arrow(), IsolateForSandbox::new_Isolate(i_isolate));
        // BytecodeArrays live in trusted space and so cannot be referenced through
        // tagged/compressed pointers from e.g. a FixedArray. Instead, we need to
        // use their in-sandbox wrapper object for that purpose.
        let mut bytes = <internal_Tagged_c3d49<BytecodeArray>>::new();
        if TryCast_BytecodeArray_732f(data, &raw mut bytes) {
            return Tagged_Object::new_TaggedImpl_1_usize(BytecodeArray::wrapper(bytes.op_arrow()).base.base);
        }
        internal_Cast_T_SourceLocation_520_1bfc1::<TrustedObject>(data, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ValidateStandaloneGraphAndPopulateArray(
        this: *mut Self,
        toplevel_sfi: internal_Tagged_c3d49<SharedFunctionInfo>,
        array: internal_Tagged_c3d49<WeakFixedArray>,
        i_isolate: *mut crate::src::execution::isolate::Isolate,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        rt::check!(SharedFunctionInfo::is_compiled(toplevel_sfi.op_arrow()), V8_Fatal, c"toplevel_sfi->is_compiled()");
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kToplevelSfi,
            Tagged_MaybeObject::internal_new_T_674_249b7::<SharedFunctionInfo>(MakeWeak::<SharedFunctionInfo>(
                toplevel_sfi,
            )),
            kDefaultMode,
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kToplevelFunctionData,
            MakeWeakOrSmi_Object(Self::ExtractSharedFunctionInfoData(toplevel_sfi, i_isolate)),
            kDefaultMode,
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kToplevelFeedbackMetadata,
            Tagged_MaybeObject::internal_new_T_674_249b7::<FeedbackMetadata>(MakeWeak::<FeedbackMetadata>(
                SharedFunctionInfo::feedback_metadata(toplevel_sfi.op_arrow()),
            )),
            kDefaultMode,
        );
        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
            SharedFunctionInfo::script(toplevel_sfi.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kScript,
            Tagged_MaybeObject::internal_new_T_674_249b7::<crate::src::objects::script::Script>(MakeWeak::<
                crate::src::objects::script::Script,
            >(script)),
            kDefaultMode,
        );
        let sfis = crate::src::objects::script::Script::infos(script.op_arrow());
        let _cmp = base_CmpEQImpl_T_i32_455_c5fa3(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::length(
                sfis.op_arrow() as *const FixedArrayBase
            )),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"sfis->length().value() == 4");
        let _cmp = CmpEQImpl_Tagged_MaybeObject_ref::<SharedFunctionInfo>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                sfis.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                0,
            ),
            MakeWeak::<SharedFunctionInfo>(toplevel_sfi),
        );
        rt::check!(_cmp, V8_Fatal, c"sfis->get(0) == MakeWeak(toplevel_sfi)");
        let eager = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                sfis.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                1,
            )
            .base
            .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpEQImpl_bool_bool(SharedFunctionInfo::is_compiled(eager.op_arrow()), eager_should_be_compiled);
        rt::check!(_cmp, V8_Fatal, c"eager->is_compiled() == eager_should_be_compiled");
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kEagerSfi,
            Tagged_MaybeObject::internal_new_T_674_249b7::<SharedFunctionInfo>(MakeWeak::<SharedFunctionInfo>(eager)),
            kDefaultMode,
        );
        if eager_should_be_compiled {
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                Self::kEagerFunctionData,
                MakeWeakOrSmi_Object(Self::ExtractSharedFunctionInfoData(eager, i_isolate)),
                kDefaultMode,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                Self::kEagerFeedbackMetadata,
                Tagged_MaybeObject::internal_new_T_674_249b7::<FeedbackMetadata>(MakeWeak::<FeedbackMetadata>(
                    SharedFunctionInfo::feedback_metadata(eager.op_arrow()),
                )),
                kDefaultMode,
            );
            let iife = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    sfis.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    2,
                )
                .base
                .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                SourceLocation::CurrentIfDebug(),
            );
            rt::check!(SharedFunctionInfo::is_compiled(iife.op_arrow()), V8_Fatal, c"iife->is_compiled()");
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                Self::kIifeSfi,
                Tagged_MaybeObject::internal_new_T_674_249b7::<SharedFunctionInfo>(MakeWeak::<SharedFunctionInfo>(
                    iife,
                )),
                kDefaultMode,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                Self::kIifeFunctionData,
                MakeWeakOrSmi_Object(Self::ExtractSharedFunctionInfoData(iife, i_isolate)),
                kDefaultMode,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
                array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                Self::kIifeFeedbackMetadata,
                Tagged_MaybeObject::internal_new_T_674_249b7::<FeedbackMetadata>(MakeWeak::<FeedbackMetadata>(
                    SharedFunctionInfo::feedback_metadata(iife.op_arrow()),
                )),
                kDefaultMode,
            );
        }
        let lazy = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                sfis.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                3,
            )
            .base
            .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
            SourceLocation::CurrentIfDebug(),
        );
        let _cmp = CmpEQImpl_bool_bool(SharedFunctionInfo::is_compiled(lazy.op_arrow()), lazy_should_be_compiled);
        rt::check!(_cmp, V8_Fatal, c"lazy->is_compiled() == lazy_should_be_compiled");
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_set_u32_Tagged_MaybeObject_WriteBarrierMode_4b1f3(
            array.op_arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            Self::kLazySfi,
            Tagged_MaybeObject::internal_new_T_674_249b7::<SharedFunctionInfo>(MakeWeak::<SharedFunctionInfo>(lazy)),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn AgeBytecodeAndGC(
        this: *mut Self,
        sfis_to_age: MergeDeserializedCodeTest_ScriptObjectFlag,
        original_objects: Handle<WeakFixedArray>,
        i_isolate: *mut crate::src::execution::isolate::Isolate,
    ) {
        for index in 0..Self::kScriptObjectsCount as i32 {
            if (sfis_to_age as i32 & 1i32.wrapping_shl(index as u32)) == 1i32.wrapping_shl(index as u32) {
                let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                        original_objects.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    )
                    .base
                    .GetHeapObjectAssumeWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(),
                    SourceLocation::CurrentIfDebug(),
                );
                SharedFunctionInfo::EnsureOldForTesting(sfi);
            }
        }
        InvokeMajorGC(i_isolate);
        // A second round of GC is necessary in case incremental marking had already
        // started before the bytecode was aged.
        InvokeMajorGC(i_isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThread {
    pub base: Thread,
    pub task_: *mut ScriptCompiler_ConsumeCodeCacheTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThread_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeThread),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeThread),
    pub Run: unsafe fn(*mut MergeDeserializedCodeTest_MergeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut MergeDeserializedCodeTest_MergeThread),
    pub Dispatch: unsafe fn(*mut MergeDeserializedCodeTest_MergeThread),
}

impl rt::Destroy for MergeDeserializedCodeTest_MergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut MergeDeserializedCodeTest_MergeThread) {
        MergeDeserializedCodeTest_MergeThread::dtor(this)
    }
}

pub static MergeDeserializedCodeTest_MergeThread_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeThread_vtable {
        destroy: MergeDeserializedCodeTest_MergeThread::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: MergeDeserializedCodeTest_MergeThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl MergeDeserializedCodeTest_MergeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ConsumeCodeCacheTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"MergeThread".as_ptr(), 0));
        (*this).base.vptr = &raw const MergeDeserializedCodeTest_MergeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = task;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ConsumeCodeCacheTask::MergeWithExistingScript((*this).task_); }
}

impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn RetainObjects(
        this: *mut Self,
        to_retain: MergeDeserializedCodeTest_ScriptObjectFlag,
        original_objects: internal_Tagged_c3d49<WeakFixedArray>,
        retained_original_objects: internal_Tagged_c3d49<FixedArray>,
        i_isolate: *mut crate::src::execution::isolate::Isolate,
    ) {
        for index in 0..Self::kScriptObjectsCount as i32 {
            if (to_retain as i32 & 1i32.wrapping_shl(index as u32)) == 1i32.wrapping_shl(index as u32) {
                let maybe = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    original_objects.op_arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    index as u32,
                );
                let mut heap_object = Tagged_HeapObject::new();
                if maybe
                    .base
                    .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut heap_object)
                {
                    <TaggedArrayBase<FixedArray, crate::src::objects::objects::Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(retained_original_objects.op_arrow() as *mut TaggedArrayBase<FixedArray, crate::src::objects::objects::Object>, index as u32, Tagged_Object::new_TaggedImpl_1_usize(heap_object.base), kDefaultMode);
                    continue;
                }
            }
            <TaggedArrayBase<FixedArray, crate::src::objects::objects::Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(retained_original_objects.op_arrow() as *mut TaggedArrayBase<FixedArray, crate::src::objects::objects::Object>, index as u32, Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(i_isolate).undefined_value().base.base.base), kDefaultMode);
        }
    }

    #[inline]
    pub unsafe fn TestOffThreadMerge(
        this: *mut Self,
        retained_before_background_merge: MergeDeserializedCodeTest_ScriptObjectFlag,
        aged_before_background_merge: MergeDeserializedCodeTest_ScriptObjectFlag,
        run_code_after_background_merge: bool,
        retained_after_background_merge: MergeDeserializedCodeTest_ScriptObjectFlag,
        aged_after_background_merge: MergeDeserializedCodeTest_ScriptObjectFlag,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, this as *mut DeserializeTest);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(this as *mut DeserializeTest) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(this as *mut DeserializeTest),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                this as *mut DeserializeTest,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        let original_objects = FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            Self::kScriptObjectsCount,
            allocation_type::kYoung,
        );
        let retained_original_objects =
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
                Self::kScriptObjectsCount,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
        let new_objects = FactoryBase::<Factory>::internal_NewWeakFixedArray_u32_AllocationType_84294(
            crate::src::execution::isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            Self::kScriptObjectsCount,
            allocation_type::kYoung,
        );
        let mut original_script = Global::<Script>::new();
        let _original_script = rt::guard(&raw mut original_script);
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(this as *mut DeserializeTest)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
                ),
                &raw mut origin,
            ));
            Self::ValidateStandaloneGraphAndPopulateArray(
                this,
                Self::GetSharedFunctionInfo_Script(script),
                original_objects.internal_op_deref_const_a21ff(),
                i_isolate,
                false,
                true,
            );
            Self::RetainObjects(
                this,
                retained_before_background_merge,
                original_objects.internal_op_deref_const_a21ff(),
                retained_original_objects.internal_op_deref_const_a21ff(),
                i_isolate,
            );
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
            if run_code_after_background_merge {
                // We must retain the v8::Script (a JSFunction) so we can run it later.
                PersistentBase::<Script>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut original_script.base,
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    &raw const script,
                );
                // It doesn't make any sense to configure a test case which says it
                // doesn't want to retain the toplevel SFI but does want to run the
                // script later.
                rt::check!(
                    (retained_before_background_merge & Self::kToplevelSfiFlag) as i32 != 0,
                    V8_Fatal,
                    c"retained_before_background_merge & kToplevelSfiFlag"
                );
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            Self::AgeBytecodeAndGC(this, aged_before_background_merge, original_objects, i_isolate);
        }
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(this as *mut DeserializeTest),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        let mut task = DeserializeThread::TakeTask(deserialize_thread);
        let _task = rt::guard(&raw mut task);
        ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
            task.op_arrow(),
            DeserializeTest::isolate(this as *mut DeserializeTest),
            DeserializeTest::NewString(
                this as *mut DeserializeTest,
                MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
        );
        // If the top-level SFI was retained and not flushed, then no merge is
        // necessary because the results from the deserialization will be discarded.
        // If nothing at all was retained, then no merge is necessary because the
        // original Script is no longer in the compilation cache. Otherwise, a merge
        // is necessary.
        let merge_expected = retained_before_background_merge != Self::kNone
            && ((retained_before_background_merge & Self::kToplevelSfiFlag) as i32 == 0
                || (aged_before_background_merge & Self::kToplevelSfiFlag) as i32 != 0);
        let _cmp = CmpEQImpl_bool_bool(
            merge_expected,
            ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"merge_expected == task->ShouldMergeWithExistingScript()");
        if merge_expected {
            rt::local!(merge_thread, MergeDeserializedCodeTest_MergeThread);
            MergeDeserializedCodeTest_MergeThread::ctor(merge_thread, task.get());
            let _merge_thread = rt::guard(merge_thread);
            rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
            Thread::Join(merge_thread as *mut Thread);
        }
        if run_code_after_background_merge {
            let script = PersistentBase::<Script>::Get(
                &raw const original_script.base,
                DeserializeTest::isolate(this as *mut DeserializeTest),
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
                &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"lazy".as_ptr()),
                &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
            // lazy_should_be_compiled
            Self::ValidateStandaloneGraphAndPopulateArray(
                this,
                Self::GetSharedFunctionInfo_Script(script),
                original_objects.internal_op_deref_const_a21ff(),
                i_isolate,
                true,
                true,
            );
        }
        Self::RetainObjects(
            this,
            retained_after_background_merge,
            original_objects.internal_op_deref_const_a21ff(),
            retained_original_objects.internal_op_deref_const_a21ff(),
            i_isolate,
        );
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope_2 = rt::guard(no_css_scope);
            Self::AgeBytecodeAndGC(this, aged_after_background_merge, original_objects, i_isolate);
        }
        let mut new_script = Global::<Script>::new();
        let _new_script = rt::guard(&raw mut new_script);
        {
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                DeserializeTest::NewString(
                    this as *mut DeserializeTest,
                    MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
                unique_ptr_CachedData::release(&raw mut cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            PersistentBase::<Script>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut new_script.base,
                DeserializeTest::isolate(this as *mut DeserializeTest),
                &raw const script,
            );
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            Self::ValidateStandaloneGraphAndPopulateArray(
                this,
                Self::GetSharedFunctionInfo_Script(script),
                new_objects.internal_op_deref_const_a21ff(),
                i_isolate,
                lazy_should_be_compiled,
                eager_should_be_compiled,
            );
        }
        // At this point, the original_objects array might still have pointers to
        // some old discarded content, such as UncompiledData from flushed
        // functions. GC again to clear it all out.
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope_3 = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
        }
        // All tracked objects from the original Script should have been reused if
        // they're still alive.
        for index in 0..Self::kScriptObjectsCount as i32 {
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                original_objects.internal_op_arrow_const_e867b().op_arrow()
                    as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
            )
            .base
            .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
                && <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    new_objects.internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    index as u32,
                )
                .base
                .IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>()
            {
                let _cmp = CmpEQImpl_6299(
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                        original_objects.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    ),
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                        new_objects.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"original_objects->get(index) == new_objects->get(index)");
            }
        }
        rt::check!(
            !Script::Run(
                Local::<Script>::op_arrow(&PersistentBase::<Script>::Get(
                    &raw const new_script.base,
                    DeserializeTest::isolate(this as *mut DeserializeTest)
                )),
                DeserializeTest::context(this as *mut DeserializeTest)
            )
            .IsEmpty(),
            V8_Fatal,
            c"!new_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_b8453::<Value, Integer>(
            &DeserializeTest::RunGlobalFunc(this as *mut DeserializeTest, c"lazy".as_ptr()),
            &Integer::New(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
        );
        rt::check!(_cmp, V8_Fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_vtable {
        destroy: MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Retain everything; age nothing.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kAllScriptObjects,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kNone,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kAllScriptObjects,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_test_info_() {
    *MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ad3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoMergeWhenAlreadyCompiled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    877,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                877,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                877,
            ),
            unique_ptr_ad3e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test,
                >::internal_new_1d570());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_NoMergeWhenAlreadyCompiled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_vtable {
        destroy: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Retain nothing.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kNone,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kNone,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kNone,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_test_info_() {
    *MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2028);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoMergeWhenOriginalWasDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    886,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                886,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                886,
            ),
            unique_ptr_2028::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test,
                >::internal_new_a8e79());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscarded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_vtable {
        destroy: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The original top-level SFI is retained by the background merge task even
        // though other retainers are discarded.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kAllScriptObjects,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kNone,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kNone,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_test_info_() {
    *MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7350);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoMergeWhenOriginalWasDiscardedLate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    895,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                895,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                895,
            ),
            unique_ptr_7350::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test,
                >::internal_new_de411());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_NoMergeWhenOriginalWasDiscardedLate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test),
    pub Setup:
        unsafe fn(*mut MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Retain all SFIs but age them.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kAllSfis,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kAllCompiledSfis,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kAllSfis,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c32b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeIntoFlushedSFIs".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    905,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                905,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                905,
            ),
            unique_ptr_c32b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test>>(
                    TestFactoryImpl::<MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test>::internal_new_2dc0f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeIntoFlushedSFIs_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasic_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasic_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test),
    pub Setup: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeBasic_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeBasic_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeBasic_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // This is a common scenario which requires a merge.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kEagerAndLazy,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kNone,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_MergeBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeBasic_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeBasic_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2a46);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MergeBasic".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        914,
                    );
                    t_2.live()
                },
                GetTypeId_MergeDeserializedCodeTest(),
                SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    914,
                ),
                SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    914,
                ),
                unique_ptr_2a46::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_MergeBasic_Test>>(
                        TestFactoryImpl::<MergeDeserializedCodeTest_MergeBasic_Test>::internal_new_be2cb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MergeDeserializedCodeTest_MergeBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasicWithFlushing_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeBasicWithFlushing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeBasicWithFlushing_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeBasicWithFlushing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeBasicWithFlushing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeBasicWithFlushing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // Also flush the eager function, which discards the IIFE.
        // This is a common scenario which requires a merge.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kEagerAndLazy,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelAndEager,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kNone,
            MergeDeserializedCodeTest::kNone,
            false,
            true,
        ); // aged_after_background_merge
    }
}

pub static MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeBasicWithFlushing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d6ec);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeBasicWithFlushing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    924,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                924,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                924,
            ),
            unique_ptr_d6ec::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_MergeBasicWithFlushing_Test>>(
                    TestFactoryImpl::<MergeDeserializedCodeTest_MergeBasicWithFlushing_Test>::internal_new_37a04(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeBasicWithFlushing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Flush the eager function after the background merge has taken place. In
        // this case, the data from the background thread points to the eager SFI but
        // not its bytecode, so the end result is that the eager SFI is not compiled
        // after completion on the main thread.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kEagerAndLazy,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kNone,
            /* aged_after_background_merge */ MergeDeserializedCodeTest::kEagerSfiFlag,
            /* lazy_should_be_compiled */ false,
            false,
        ); // eager_should_be_compiled
    }
}

pub static MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1663);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeBasicWithLateFlushing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    935,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                935,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                935,
            ),
            unique_ptr_1663::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test,
                >::internal_new_baf08());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeBasicWithLateFlushing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_vtable {
        destroy: MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // The original script is run after the background merge, causing the
        // top-level SFI and lazy SFI to become compiled. However, no SFIs are
        // created when running the script, so the main thread needn't redo the merge.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kToplevelEagerAndLazy,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelSfiFlag,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kAllScriptObjects,
            /* aged_after_background_merge */ MergeDeserializedCodeTest::kNone,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

pub static MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_test_info_() {
    *MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_99e0_a99e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RunScriptButNoReMergeNecessary".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    949,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                949,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                949,
            ),
            __Cr_unique_ptr_99e0_a99e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test,
                >::internal_new_47b1a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_RunScriptButNoReMergeNecessary_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MainThreadReMerge_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MainThreadReMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test),
    pub Setup:
        unsafe fn(*mut MergeDeserializedCodeTest_MainThreadReMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MainThreadReMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MainThreadReMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MainThreadReMerge_Test_vtable {
        destroy: MergeDeserializedCodeTest_MainThreadReMerge_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MainThreadReMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MainThreadReMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MainThreadReMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MainThreadReMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // By flushing the eager SFI early, we cause the IIFE SFI to disappear
        // entirely. When the original script runs after the background merge, the
        // IIFE SFI is recreated. Thus, the main thread must redo the merge.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kToplevelEagerAndLazy,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kAllScriptObjects,
            /* aged_after_background_merge */ MergeDeserializedCodeTest::kToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

pub static MergeDeserializedCodeTest_MainThreadReMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MainThreadReMerge_Test_test_info_() {
    *MergeDeserializedCodeTest_MainThreadReMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62ef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MainThreadReMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    961,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                961,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                961,
            ),
            unique_ptr_62ef::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_MainThreadReMerge_Test>>(
                    TestFactoryImpl::<MergeDeserializedCodeTest_MainThreadReMerge_Test>::internal_new_bd38c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MainThreadReMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_Regress1360024_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_Regress1360024_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test),
    pub Setup: unsafe fn(*mut MergeDeserializedCodeTest_Regress1360024_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_Regress1360024_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_Regress1360024_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_Regress1360024_Test_vtable {
        destroy: MergeDeserializedCodeTest_Regress1360024_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_Regress1360024_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_Regress1360024_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_Regress1360024_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_Regress1360024_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // This test case triggers a re-merge on the main thread, similar to
        // MainThreadReMerge. However, it does not retain the lazy function's SFI at
        // any step, which causes the merge to use the SFI from the newly deserialized
        // script for that function. This exercises a bug in the original
        // implementation where the re-merging on the main thread would crash if the
        // merge algorithm had selected any uncompiled SFIs from the new script.
        MergeDeserializedCodeTest::TestOffThreadMerge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ MergeDeserializedCodeTest::kToplevelAndEager,
            /* aged_before_background_merge */ MergeDeserializedCodeTest::kToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ MergeDeserializedCodeTest::kToplevelAndEager,
            /* aged_after_background_merge */ MergeDeserializedCodeTest::kToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

pub static MergeDeserializedCodeTest_Regress1360024_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_Regress1360024_Test_test_info_() {
    *MergeDeserializedCodeTest_Regress1360024_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9973_99973);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress1360024".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    973,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                973,
            ),
            __Cr_unique_ptr_9973_99973::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_Regress1360024_Test>>(
                    TestFactoryImpl::<MergeDeserializedCodeTest_Regress1360024_Test>::internal_new_be338(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_Regress1360024_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        let mut original_script = Global::<Script>::new();
        let _original_script = rt::guard(&raw mut original_script);
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_TestBody_kSourceCode.p() as *const i8,
                ),
                &raw mut origin,
            ));
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
            // Retain the v8::Script (a JSFunction) so we can run it later.
            PersistentBase::<Script>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut original_script.base,
                DeserializeTest::isolate(&raw mut (*this).base.base),
                &raw const script,
            );
        }
        // Age the top-level bytecode so that the Isolate compilation cache will
        // contain only the Script.
        SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(
            PersistentBase::<Script>::Get(
                &raw const original_script.base,
                DeserializeTest::isolate(&raw mut (*this).base.base),
            ),
        ));
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            InvokeMajorGC(i_isolate);
        }
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        let mut task = DeserializeThread::TakeTask(deserialize_thread);
        let _task = rt::guard(&raw mut task);
        // At this point, the cached script's top-level SFI is not compiled, so a
        // background merge is recommended.
        ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
            task.op_arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_TestBody_kSourceCode.p() as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
        );
        rt::check!(
            ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
            V8_Fatal,
            c"task->ShouldMergeWithExistingScript()"
        );
        // Run the original script, which will cause its top-level SFI to become
        // compiled again, and make the SFI for the nested function exist.
        rt::check!(
            !Script::Run(
                Local::<Script>::op_arrow(&PersistentBase::<Script>::Get(
                    &raw const original_script.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base)
                )),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .IsEmpty(),
            V8_Fatal,
            c"!original_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        // The background merge does nothing and requests no follow-up work on the
        // main thread because the original script has the same SFIs at the same level
        // of compiledness.
        rt::local!(merge_thread, MergeDeserializedCodeTest_MergeThread);
        MergeDeserializedCodeTest_MergeThread::ctor(merge_thread, task.get());
        let _merge_thread = rt::guard(merge_thread);
        rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
        Thread::Join(merge_thread as *mut Thread);
        // Complete compilation on the main thread. Even though no follow-up work is
        // required, this step should reuse the original script.
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_TestBody_kSourceCode.p() as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            unique_ptr_CachedData::release(&raw mut cached_data),
            unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
        );
        let _source = rt::guard(&raw mut source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::kConsumeCodeCache,
            ScriptCompiler::kNoCacheNoReason,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
            MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script),
            MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(PersistentBase::<Script>::Get(
                &raw const original_script.base,
                DeserializeTest::isolate(&raw mut (*this).base.base),
            )),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"GetSharedFunctionInfo(script) == GetSharedFunctionInfo(original_script.Get(isolate()))"
        );
    }
}

pub static MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2313);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeWithNoFollowUpWork".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    988,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                988,
            ),
            unique_ptr_2313::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test>>(
                    TestFactoryImpl::<MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test>::internal_new_49c24(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

pub static MergeDeserializedCodeTest_MergeWithNoFollowUpWork_Test_TestBody_kSourceCode: rt::Const<[i8; 16]> =
    rt::Const::new(rt::chars(b"function f() {}"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kSourceCode.p() as *const i8,
                ),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Cause the function to become compiled before creating the code cache.
            let expected = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kFunctionText.p() as *const u8,
                new_string_type::kNormal,
                -1,
            ));
            let actual = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"f".as_ptr());
            rt::check!(
                Value::StrictEquals(Local::<String_>::op_arrow(&raw const expected) as *const Value, actual),
                V8_Fatal,
                c"expected->StrictEquals(actual)"
            );
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(i_isolate));
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope_2 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kSourceCode.p() as *const i8,
                ),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            InvokeMajorGC(i_isolate);
        }
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        let mut task = DeserializeThread::TakeTask(deserialize_thread);
        let _task = rt::guard(&raw mut task);
        // At this point, the cached script's function 'f' is not compiled, but the
        // matching function in the deserialized graph is compiled, so a background
        // merge is recommended.
        ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
            task.op_arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kSourceCode.p() as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
        );
        rt::check!(
            ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
            V8_Fatal,
            c"task->ShouldMergeWithExistingScript()"
        );
        rt::local!(merge_thread, MergeDeserializedCodeTest_MergeThread);
        MergeDeserializedCodeTest_MergeThread::ctor(merge_thread, task.get());
        let _merge_thread = rt::guard(merge_thread);
        rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
        Thread::Join(merge_thread as *mut Thread);
        // Complete compilation on the main thread. This step installs compiled data
        // for the function 'f'.
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kSourceCode.p() as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            unique_ptr_CachedData::release(&raw mut cached_data),
            unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
        );
        let _source = rt::guard(&raw mut source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::kConsumeCodeCache,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            !Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .IsEmpty(),
            V8_Fatal,
            c"!script->Run(context()).IsEmpty()"
        );
        // Ensure that we can get the string representation of 'f', which requires the
        // ScopeInfo to be set correctly.
        let expected = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kFunctionText.p() as *const u8,
            new_string_type::kNormal,
            -1,
        ));
        let actual = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"f".as_ptr());
        rt::check!(
            Value::StrictEquals(Local::<String_>::op_arrow(&raw const expected) as *const Value, actual),
            V8_Fatal,
            c"expected->StrictEquals(actual)"
        );
    }
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeThatCompilesLazyFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1072,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1072,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1072,
            ),
            unique_ptr_63d5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test,
                >::internal_new_d47ca());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kSourceCode: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"var f = function () {var s = f.toString(); f = null; return s;};"));

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunction_Test_TestBody_kFunctionText: rt::Const<[u8; 56]> =
    rt::Const::new(rt::filled(
        [
            102u8, 117, 110, 99, 116, 105, 111, 110, 32, 40, 41, 32, 123, 118, 97, 114, 32, 115, 32, 61, 32, 102, 46,
            116, 111, 83, 116, 114, 105, 110, 103, 40, 41, 59, 32, 102, 32, 61, 32, 110, 117, 108, 108, 59, 32, 114,
            101, 116, 117, 114, 110, 32, 115, 59, 125,
        ],
        0u8,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).verify_code_merge, true);
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_TestBody_kSourceCode
                        .p() as *const i8,
                ),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Cause the inner function to become compiled before creating the code
            // cache.
            let actual = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"f".as_ptr());
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                42,
                Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                    Local::<Value>::op_arrow(&raw const actual),
                    DeserializeTest::context(&raw mut (*this).base.base),
                )),
            );
            rt::check!(_cmp, V8_Fatal, c"42 == actual->Int32Value(context()).FromJust()");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
        }
        CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(i_isolate));
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope_2 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_TestBody_kSourceCode
                        .p() as *const i8,
                ),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
            InvokeMajorGC(i_isolate);
        }
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        let mut task = DeserializeThread::TakeTask(deserialize_thread);
        let _task = rt::guard(&raw mut task);
        ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
            task.op_arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_TestBody_kSourceCode.p()
                    as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
        );
        rt::check!(
            ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
            V8_Fatal,
            c"task->ShouldMergeWithExistingScript()"
        );
        // Request block at sync point before background thread reads outer scope
        // info.
        {
            rt::temp!(t_1, basic_string<i8>);
            SynchronizationPointSupport::RequestBlockAt(
                SynchronizationPointSupport::Get(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"BeforeGetOuterScopeInfo".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                TimeDelta::FromSeconds(10),
            );
        }
        rt::local!(merge_thread, MergeDeserializedCodeTest_MergeThread);
        MergeDeserializedCodeTest_MergeThread::ctor(merge_thread, task.get());
        let _merge_thread = rt::guard(merge_thread);
        rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
        // Wait until background merge is paused at the sync point.
        rt::check!(SynchronizationPointSupport::WaitUntilBlocked(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"BeforeGetOuterScopeInfo".as_ptr(), __size_: 23, _of: std::marker::PhantomData }, TimeDelta::FromSeconds(10)), V8_Fatal, c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"BeforeGetOuterScopeInfo\", base::TimeDelta::FromSeconds(10))");
        // While background merge is paused before reading outer scope info, trigger
        // real lazy compilation of 'f' on the main thread.
        let actual = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"f".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            42,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const actual),
                DeserializeTest::context(&raw mut (*this).base.base),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == actual->Int32Value(context()).FromJust()");
        // Resume the background merge thread.
        rt::check!(
            SynchronizationPointSupport::Resume(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"BeforeGetOuterScopeInfo".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData
                }
            ),
            V8_Fatal,
            c"base::SynchronizationPointSupport::Get()->Resume( \"BeforeGetOuterScopeInfo\")"
        );
        Thread::Join(merge_thread as *mut Thread);
        // Complete compilation on the main thread.
        let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            DeserializeTest::NewString(
                &raw mut (*this).base.base,
                MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_TestBody_kSourceCode.p()
                    as *const i8,
            ),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            unique_ptr_CachedData::release(&raw mut cached_data),
            unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
        );
        let _source = rt::guard(&raw mut source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::kConsumeCodeCache,
            ScriptCompiler::kNoCacheNoReason,
        ));
        rt::check!(
            !Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .IsEmpty(),
            V8_Fatal,
            c"!script->Run(context()).IsEmpty()"
        );
        let actual = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"f".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            42,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const actual),
                DeserializeTest::context(&raw mut (*this).base.base),
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"42 == actual->Int32Value(context()).FromJust()");
    }
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_845a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeThatCompilesLazyFunctionWithOuterScopeInfo".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1173,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1173,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1173,
            ),
            unique_ptr_845a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test,
                >::internal_new_9e64a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

pub static MergeDeserializedCodeTest_MergeThatCompilesLazyFunctionWithOuterScopeInfo_Test_TestBody_kSourceCode: rt::Const<[i8; 146]> = rt::Const::new(rt::chars(b"var outer = function () {\n  var x = 1;\n  var g = function () { return x; };\n  var f = function () { return 42; };\n  return f;\n};\nvar f = outer();"));

/// POC: Relaxed-store publication of fresh SharedFunctionInfo into
/// Script::infos() read concurrently by BackgroundMergeTask without acquire.
///
/// Writer (main thread): calling an uncompiled outer closure triggers lazy
/// compilation, which for every nested function literal calls
/// Compiler::GetSharedFunctionInfo -> NewSharedFunctionInfoForLiteral ->
/// SharedFunctionInfo::SetScript. SetScript publishes the freshly-allocated
/// SFI into the live cached Script's infos() WeakFixedArray with a relaxed
/// store (fixed-array-inl.h TaggedArrayBase::set -> Relaxed_Store).
///
/// Reader (background thread): BackgroundMergeTask::BeginMergeInBackground
/// iterates the same infos() array and relaxed-loads each slot
/// (compiler.cc:2447), then immediately dereferences the loaded object
/// (HasBytecodeArray / scope_info / RecordScopeInfos at 2466-2504).
///
/// There is no release fence between SFI field initialisation and the infos()
/// pointer store, and no acquire on the infos() load. TSAN reports this as a
/// data race; on ARM/ARM64 the background thread may observe the new pointer
/// before the SFI's field stores are visible.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_vtable {
        destroy: MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // POC: Relaxed-store publication of fresh SharedFunctionInfo into
        // Script::infos() read concurrently by BackgroundMergeTask without acquire.
        //
        // Writer (main thread): calling an uncompiled outer closure triggers lazy
        // compilation, which for every nested function literal calls
        // Compiler::GetSharedFunctionInfo -> NewSharedFunctionInfoForLiteral ->
        // SharedFunctionInfo::SetScript. SetScript publishes the freshly-allocated
        // SFI into the live cached Script's infos() WeakFixedArray with a relaxed
        // store (fixed-array-inl.h TaggedArrayBase::set -> Relaxed_Store).
        //
        // Reader (background thread): BackgroundMergeTask::BeginMergeInBackground
        // iterates the same infos() array and relaxed-loads each slot
        // (compiler.cc:2447), then immediately dereferences the loaded object
        // (HasBytecodeArray / scope_info / RecordScopeInfos at 2466-2504).
        //
        // There is no release fence between SFI field initialisation and the infos()
        // pointer store, and no acquire on the infos() load. TSAN reports this as a
        // data race; on ARM/ARM64 the background thread may observe the new pointer
        // before the SFI's field stores are visible.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).lazy_compile_dispatcher, false);
        // Source layout (literal-id order):
        //   [0]                toplevel
        //   [1..kPadLiterals]  many padding closures, each with many nested
        //                      literals -> the deserialised cache contains an SFI
        //                      for every one of these slots, so the background
        //                      merge does non-trivial work per slot and takes
        //                      milliseconds to walk the array.
        //   [tail..]           kNumQuick small closures with one nested literal
        //                      each. Calling these on the main thread is fast and
        //                      allocates fresh SFIs into the *high-index* infos()
        //                      slots while the merge loop is still walking towards
        //                      them.
        let kNumPad: i32 = 60;
        let kPadInner: i32 = 400;
        let kNumQuick: i32 = 200;
        rt::local!(src, basic_string<i8>);
        <basic_string<i8>>::ctor_0(src, c"var pad = [];\n".as_ptr(), rt::zeroed!(allocator<i8>));
        let _src = rt::guard(src);
        for o in 0..kNumPad {
            {
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"pad[".as_ptr(), {
                            to_string_i32(t_3.p(), o);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c"] = function(){\n".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(src, t_1.live());
            }
            for j in 0..kPadInner {
                {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(t_7.p(), c"  var g".as_ptr(), {
                                                to_string_i32(t_8.p(), j);
                                                t_8.live()
                                            });
                                            t_7.live()
                                        },
                                        c" = function(){return ".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                {
                                    to_string_i32(t_9.p(), j);
                                    t_9.live()
                                },
                            );
                            t_5.live()
                        },
                        c";};\n".as_ptr(),
                    );
                    <basic_string<i8>>::op_add_assign_string_ref(src, t_4.live());
                }
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(src, c"};\n".as_ptr());
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(src, c"var quick = [];\n".as_ptr());
        for q in 0..kNumQuick {
            {
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_10.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_11.p(), c"quick[".as_ptr(), {
                            to_string_i32(t_12.p(), q);
                            t_12.live()
                        });
                        t_11.live()
                    },
                    c"] = function(){ let c=1; var i=function(){return c;}; };\n".as_ptr(),
                );
                <basic_string<i8>>::op_add_assign_string_ref(src, t_10.live());
            }
        }
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        // 1) Compile, run the toplevel (creates JSFunctions for outers), call every
        // outer so that *all* nested SFIs exist and get serialised into the code
        // cache. A fully-populated cache makes the background merge do non-trivial
        // work for every slot, lengthening the race window.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(&raw mut (*this).base.base, <basic_string<i8>>::__Cr_c_str_const_e0295(src)),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Compile all padding + quick closures so the code cache is fully
            // populated; this makes the deserialised new_script have an SFI in every
            // slot, so the background merge does work for every iteration.
            rt::check!(!Script::Run(Local::<Script>::op_arrow(&MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::NewString(&raw mut (*this).base.base, c"for (var p of pad) p(); for (var q of quick) q();".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), DeserializeTest::context(&raw mut (*this).base.base)).IsEmpty(), V8_Fatal, c"!Script::Compile( context(), NewString(\"for (var p of pad) p(); for (var q of quick) q();\")) .ToLocalChecked() ->Run(context()) .IsEmpty()");
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script))),
            );
            // Age every compiled SFI in the live cached Script's infos()
            let i_script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<
                crate::src::objects::script::Script,
            >(
                SharedFunctionInfo::script(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script).op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let old_infos = Handle::<WeakFixedArray>::internal_new_T_Isolate_ptr_8d6f3(
                crate::src::objects::script::Script::infos(i_script.op_arrow()),
                i_isolate,
            );
            // Age every compiled SFI so its bytecode is flushed on the next GC. This
            // drops the only strong references to the nested SFIs (the outer constant
            // pools), so after GC the nested infos() slots become cleared and
            // subsequent lazy compilation will allocate *fresh* SFIs there.
            let mut k: u32 = 0;
            while k < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                old_infos.internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
            )) {
                let mo = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                    old_infos.internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    k,
                );
                let mut ho = Tagged_HeapObject::new();
                if mo.base.GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut ho)
                    && Is_SharedFunctionInfo_HeapObject(ho)
                {
                    let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                        ho,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if SharedFunctionInfo::is_compiled(sfi.op_arrow()) {
                        SharedFunctionInfo::EnsureOldForTesting(sfi);
                    }
                }
                k = k.wrapping_add(1);
            }
        }
        {
            rt::local!(no_css, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css = rt::guard(no_css);
            InvokeMajorGC(i_isolate);
            InvokeMajorGC(i_isolate);
        }
        // Pre-fetch the surviving quick JSFunctions so the lazy-compile loop below
        // has minimal overhead between merge_thread.Start() and the first SetScript.
        rt::local!(quick_funcs, vector_Global_Function);
        vector_Global_Function::__Cr_ctor_usize_d1751(quick_funcs, kNumQuick as usize);
        let _quick_funcs = rt::guard(quick_funcs);
        {
            let _handle_scope_2 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let arr = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&DeserializeTest::context(
                    &raw mut (*this).base.base,
                )))),
                DeserializeTest::context(&raw mut (*this).base.base),
                Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"quick".as_ptr(),
                )),
            ))
            .v8_As_const_432_fa655::<Object>();
            for q in 0..kNumQuick {
                let f = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Object>::op_arrow(&raw const arr),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    q as u32,
                ));
                rt::check!(Value::IsFunction(Local::<Value>::op_arrow(&raw const f)), V8_Fatal, c"f->IsFunction()");
                PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
                    vector_Global_Function::op_index(quick_funcs, q as usize) as *mut PersistentBase<Function>,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &f.v8_As_const_432_fa655::<Function>(),
                );
            }
        }
        // 2) Deserialise the (fully-populated) cache off-thread.
        rt::local!(deserialize_thread, DeserializeThread);
        DeserializeThread::ctor(
            deserialize_thread,
            ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ),
        );
        let _deserialize_thread = rt::guard(deserialize_thread);
        rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
        Thread::Join(deserialize_thread as *mut Thread);
        let mut task = DeserializeThread::TakeTask(deserialize_thread);
        let _task = rt::guard(&raw mut task);
        ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
            task.op_arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::NewString(&raw mut (*this).base.base, <basic_string<i8>>::__Cr_c_str_const_e0295(src)),
            &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
        );
        rt::check!(
            ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
            V8_Fatal,
            c"task->ShouldMergeWithExistingScript()"
        );
        // 3) RACE: start the background merge, then on the main thread immediately
        // lazy-compile the small `quick` closures.
        //
        // Background: BeginMergeInBackground iterates all ~24k infos() slots,
        // relaxed-loading each one (compiler.cc:2447) and dereferencing every weak
        // entry (HasBytecodeArray / scope_info / SetScopeInfo / RecordScopeInfos at
        // compiler.cc:2466-2504) without any acquire fence or lock.
        //
        // Main thread: each quick[q]() call lazy-compiles the closure body,
        // creating a fresh nested SharedFunctionInfo (published into the live
        // Script's infos() via SetScript -> WeakFixedArray::set -> Relaxed_Store)
        // and installing a fresh ScopeInfo on the existing quick[q] SFI -- both
        // mutate state reachable from old_script->infos() while the background
        // merge is reading and writing the same fields with plain non-atomic
        // accessors (e.g. TaggedField::load at tagged-field-inl.h:234).
        rt::local!(merge_thread, MergeDeserializedCodeTest_MergeThread);
        MergeDeserializedCodeTest_MergeThread::ctor(merge_thread, task.get());
        let _merge_thread = rt::guard(merge_thread);
        rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
        {
            let _handle_scope_3 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            for q in 0..kNumQuick {
                MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
                    Local::<Function>::op_arrow(&PersistentBase::<Function>::Get(
                        vector_Global_Function::op_index(quick_funcs, q as usize) as *const PersistentBase<Function>,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    )),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    Local::<Value>::new_T_373::<Primitive>(Undefined(DeserializeTest::isolate(
                        &raw mut (*this).base.base,
                    ))),
                    0,
                    std::ptr::null_mut::<Local<Value>>(),
                ));
            }
        }
        Thread::Join(merge_thread as *mut Thread);
    }
}

pub static MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_test_info_() {
    *MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d7a7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DISABLED_ConcurrentLazyCompileDuringBackgroundMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1306,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1306,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1306,
            ),
            unique_ptr_d7a7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test,
                >::internal_new_919bf());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_DISABLED_ConcurrentLazyCompileDuringBackgroundMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_vtable {
        destroy: MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let kSimultaneousScripts: i32 = 10;
        let mut cached_data = vector_unique_ptr_CachedData::new();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                rt::EMPTY.as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
                ),
                &raw mut origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            // Create a bunch of copies of the code cache data.
            for _ in 0..kSimultaneousScripts {
                vector_unique_ptr_CachedData::__Cr_emplace_back_T_1091_d12f9(
                    &raw mut cached_data,
                    &mut ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(
                        &raw const script,
                    ))),
                );
            }
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::local!(no_stack_scanning, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_stack_scanning,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_stack_scanning = rt::guard(no_stack_scanning);
            InvokeMajorGC(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            InvokeMajorGC(i_isolate);
        }
        // Start several background deserializations.
        let mut deserialize_threads = vector_unique_ptr_DeserializeThread::new();
        let _deserialize_threads = rt::guard(&raw mut deserialize_threads);
        for i in 0..kSimultaneousScripts {
            vector_unique_ptr_DeserializeThread::__Cr_push_back_T_73067(
                &raw mut deserialize_threads,
                &mut rt::scoped(make_unique_DeserializeThread_0(ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    make_unique_CachedData_0(
                        (*(*vector_unique_ptr_CachedData::op_index(&raw mut cached_data, i as usize)).op_arrow()).data,
                        (*(*vector_unique_ptr_CachedData::op_index(&raw mut cached_data, i as usize)).op_arrow())
                            .length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                )))
                .0,
            );
        }
        for i in 0..kSimultaneousScripts {
            rt::check!(
                Thread::Start(
                    (*vector_unique_ptr_DeserializeThread::op_index(&raw mut deserialize_threads, i as usize))
                        .op_arrow() as *mut Thread
                ),
                V8_Fatal,
                c"deserialize_threads[i]->Start()"
            );
        }
        for i in 0..kSimultaneousScripts {
            Thread::Join(
                (*vector_unique_ptr_DeserializeThread::op_index(&raw mut deserialize_threads, i as usize)).op_arrow()
                    as *mut Thread,
            );
        }
        // Start background merges for all of those simultaneous scripts.
        let mut tasks = vector_unique_ptr_ConsumeCodeCacheTask::new();
        let _tasks = rt::guard(&raw mut tasks);
        let mut merge_threads = vector_unique_ptr_MergeThread::new();
        let _merge_threads = rt::guard(&raw mut merge_threads);
        for i in 0..kSimultaneousScripts {
            vector_unique_ptr_ConsumeCodeCacheTask::__Cr_push_back_T_73067(
                &raw mut tasks,
                &mut rt::scoped(DeserializeThread::TakeTask(
                    (*vector_unique_ptr_DeserializeThread::op_index(&raw mut deserialize_threads, i as usize))
                        .op_arrow(),
                ))
                .0,
            );
            ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
                (*vector_unique_ptr_ConsumeCodeCacheTask::op_index(&raw mut tasks, i as usize)).op_arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            );
            rt::check!(
                ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(
                    (*vector_unique_ptr_ConsumeCodeCacheTask::op_index(&raw mut tasks, i as usize)).op_arrow()
                ),
                V8_Fatal,
                c"tasks[i]->ShouldMergeWithExistingScript()"
            );
            vector_unique_ptr_MergeThread::__Cr_push_back_T_73067(
                &raw mut merge_threads,
                &mut rt::scoped(make_unique_MergeThread_0(
                    (*vector_unique_ptr_ConsumeCodeCacheTask::op_index(&raw mut tasks, i as usize)).get(),
                ))
                .0,
            );
        }
        for i in 0..kSimultaneousScripts {
            rt::check!(
                Thread::Start(
                    (*vector_unique_ptr_MergeThread::op_index(&raw mut merge_threads, i as usize)).op_arrow()
                        as *mut Thread
                ),
                V8_Fatal,
                c"merge_threads[i]->Start()"
            );
        }
        for i in 0..kSimultaneousScripts {
            Thread::Join((*vector_unique_ptr_MergeThread::op_index(&raw mut merge_threads, i as usize)).op_arrow()
                as *mut Thread);
        }
        // Complete compilation of each script on the main thread. The first one will
        // actually finish its merge; the others will abandon their in-progress merges
        // and instead use the result from the first script since it will be in the
        // Isolate compilation cache.
        let mut first_script_sfi = Handle::<SharedFunctionInfo>::new();
        for i in 0..kSimultaneousScripts {
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_kSourceCode.p() as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
                unique_ptr_CachedData::release(vector_unique_ptr_CachedData::op_index(
                    &raw mut cached_data,
                    i as usize,
                )),
                unique_ptr_ConsumeCodeCacheTask::release(vector_unique_ptr_ConsumeCodeCacheTask::op_index(
                    &raw mut tasks,
                    i as usize,
                )),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            if i == 0 {
                first_script_sfi = internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
                    MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script),
                    i_isolate,
                );
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<SharedFunctionInfo, SharedFunctionInfo>(
                    first_script_sfi.internal_op_deref_const_a21ff(),
                    MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script),
                );
                rt::check!(_cmp, V8_Fatal, c"*first_script_sfi == GetSharedFunctionInfo(script)");
            }
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
        }
    }
}

pub static MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_test_info_() {
    *MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5d89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeThatStartsButDoesNotFinish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1457,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1457,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1457,
            ),
            unique_ptr_5d89::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test,
                >::internal_new_17ff6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_MergeThatStartsButDoesNotFinish_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test),
    pub TearDown: unsafe fn(*mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test),
    pub TestBody: unsafe fn(*mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_vtable {
        destroy: MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let mut cached_data = unique_ptr_CachedData::new_157();
        let _cached_data = rt::guard(&raw mut cached_data);
        rt::local!(scope, DeserializeTest_IsolateAndContextScope);
        DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
        let _scope = rt::guard(scope);
        let i_isolate =
            DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
        let mut default_origin = PersistentScriptOrigin::new(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                &raw mut (*this).base.base,
                c"http://example.com/test.js".as_ptr(),
            )),
        );
        let _default_origin = rt::guard(&raw mut default_origin);
        // Setup: define `await` and `top` in global scope for classic script parse.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let setup = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"var await = 6; globalThis.top = globalThis;".as_ptr(),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const setup),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!setup->Run(context()).IsEmpty()"
            );
        }
        // Step 1: Compile and run as a classic script, populating the Isolate
        // compilation cache and retaining catch-block closures in globalThis.__keep.
        // Also compile as a module with the same resource name and create a module
        // code cache, then age and flush the classic script's top-level bytecode.
        {
            let _handle_scope_2 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut classic_origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                &raw mut classic_origin,
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            rt::local!(module_origin, ScriptOrigin);
            ScriptOrigin::ctor(
                module_origin,
                Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"http://example.com/test.js".as_ptr(),
                )),
                0,
                0,
                false,
                -1,
                Local::<Value>::new(),
                false,
                false,
                /* is_module= */ true,
                Local::<Data>::new(),
            );
            let mut module_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                module_origin,
                std::ptr::null_mut::<ScriptCompiler_CachedData>(),
                std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
            );
            let _module_source = rt::guard(&raw mut module_source);
            let module = MaybeLocal::<Module>::ToLocalChecked(&mut ScriptCompiler::CompileModule(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                &raw mut module_source,
                ScriptCompiler::kNoCompileOptions,
                ScriptCompiler::kNoCacheNoReason,
            ));
            unique_ptr_CachedData::reset_CachedData_ptr(
                &raw mut cached_data,
                ScriptCompiler::CreateCodeCache_Local_UnboundModuleScript(Module::GetUnboundModuleScript(Local::<
                    Module,
                >::op_arrow(
                    &raw const module,
                ))),
            );
            SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script));
        }
        // Step 2: Flush the classic script's top-level bytecode via major GC.
        {
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
            InvokeMajorGC(i_isolate);
        }
        // Step 3a: Start off-thread consumption of the MODULE code cache, then notify
        // SourceTextAvailable with the CLASSIC ScriptOrigin after Run() completes.
        {
            let mut task_cached_data = make_unique_CachedData_0(
                (*cached_data.op_arrow()).data,
                (*cached_data.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let _task_cached_data = rt::guard(&raw mut task_cached_data);
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    make_unique_CachedData_0(
                        (*cached_data.op_arrow()).data,
                        (*cached_data.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let mut task = DeserializeThread::TakeTask(deserialize_thread);
            let _task = rt::guard(&raw mut task);
            ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
                task.op_arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            );
            rt::check!(
                !ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
                V8_Fatal,
                c"!task->ShouldMergeWithExistingScript()"
            );
            let _handle_scope_3 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
                unique_ptr_CachedData::release(&raw mut task_cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
            );
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(!script.base.base.IsEmpty(), V8_Fatal, c"!script.IsEmpty()");
            rt::check!(
                (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"source.GetCachedData()->rejected"
            );
            // Age and flush the recompiled classic script's top-level bytecode again so
            // Step 3b also sees a flushed Script in the Isolate compilation cache.
            SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script));
        }
        {
            rt::local!(no_css_scope, DisableConservativeStackScanningScopeForTesting);
            DisableConservativeStackScanningScopeForTesting::ctor(
                no_css_scope,
                crate::src::execution::isolate::Isolate::heap(i_isolate),
            );
            let _no_css_scope_2 = rt::guard(no_css_scope);
            InvokeMajorGC(i_isolate);
            InvokeMajorGC(i_isolate);
        }
        // Step 3b: Also test calling SourceTextAvailable on the main thread BEFORE
        // Run() executes on the background thread.
        {
            let mut task_cached_data = make_unique_CachedData_0(
                (*cached_data.op_arrow()).data,
                (*cached_data.op_arrow()).length,
                ScriptCompiler_CachedData::BufferNotOwned,
            );
            let _task_cached_data_2 = rt::guard(&raw mut task_cached_data);
            let mut task = unique_ptr_ConsumeCodeCacheTask::new_165(ScriptCompiler::StartConsumingCodeCache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_CachedData_0(
                    (*cached_data.op_arrow()).data,
                    (*cached_data.op_arrow()).length,
                    ScriptCompiler_CachedData::BufferNotOwned,
                ),
            ));
            let _task_2 = rt::guard(&raw mut task);
            ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(
                task.op_arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
            );
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(deserialize_thread, unique_ptr_ConsumeCodeCacheTask::release(&raw mut task));
            let _deserialize_thread_2 = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            unique_ptr_ConsumeCodeCacheTask::op_assign_unique_ptr_ConsumeCodeCacheTask_ref(
                &raw mut task,
                &mut rt::scoped(DeserializeThread::TakeTask(deserialize_thread)).0,
            );
            rt::check!(
                !ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
                V8_Fatal,
                c"!task->ShouldMergeWithExistingScript()"
            );
            let _handle_scope_4 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource.p()
                        as *const i8,
                ),
                &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin),
                unique_ptr_CachedData::release(&raw mut task_cached_data),
                unique_ptr_ConsumeCodeCacheTask::release(&raw mut task),
            );
            let _source_2 = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(!script.base.base.IsEmpty(), V8_Fatal, c"!script.IsEmpty()");
            rt::check!(
                (*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"source.GetCachedData()->rejected"
            );
            let run_kept = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"for (const f of globalThis.__keep) f();".as_ptr(),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const run_kept),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!run_kept->Run(context()).IsEmpty()"
            );
        }
    }
}

pub static MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_test_info_() {
    *MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9be2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ModuleCacheClassicScriptMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1551,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1551,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1551,
            ),
            unique_ptr_9be2::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test>,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test,
                >::internal_new_8c45e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

pub static MergeDeserializedCodeTest_ModuleCacheClassicScriptMismatch_Test_TestBody_kPolyglotSource: rt::Const<[i8; 320]> = rt::Const::new(rt::chars(b"let L0 = 1;\nvar z, o;\nfunction g() { throw 1; }\nfunction K(a, b) { var t = globalThis.top; (t.__keep = t.__keep || []).push(a, b); }\nz = await /1; function lazyOuter() { function inner() {} } { try { g() } catch /* 1, o = { a: function () {}, 'NAMENAMENAMENAME' //*/\n(e) { K(() => e, function later() { return e }) } }\n"));

/// Regression test for crbug.com/589815794:
/// Serializer::ObjectSerializer::VisitPointers must not coalesce ReadOnlySpace
/// slots into OutputRawData runs, because BackgroundMergeTask can concurrently
/// overwrite ScopeInfo::inferred_function_name with a mutable heap string
/// between VisitPointers and OutputRawData's PutRaw, leaving a raw dangling
/// compressed heap pointer in the serialized code cache.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test {
    pub base: MergeDeserializedCodeTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test),
    pub SetUp: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test),
    pub TearDown:
        unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test),
    pub TestBody:
        unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test),
    pub Setup: unsafe fn(
        *mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_vtable {
        destroy: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test::dtor,
        delete: |p0| unsafe {
            MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MergeDeserializedCodeTest::ctor(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            &raw const MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // Regression test for crbug.com/589815794:
        // Serializer::ObjectSerializer::VisitPointers must not coalesce ReadOnlySpace
        // slots into OutputRawData runs, because BackgroundMergeTask can concurrently
        // overwrite ScopeInfo::inferred_function_name with a mutable heap string
        // between VisitPointers and OutputRawData's PutRaw, leaving a raw dangling
        // compressed heap pointer in the serialized code cache.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(merge_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            merge_scope,
            &raw mut (*v8_flags.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let _merge_scope = rt::guard(merge_scope);
        rt::local!(lazy_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(lazy_scope, &raw mut (*v8_flags.p()).lazy, true);
        let _lazy_scope = rt::guard(lazy_scope);
        rt::local!(flush_scope, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(flush_scope, &raw mut (*v8_flags.p()).flush_bytecode, true);
        let _flush_scope = rt::guard(flush_scope);
        let mut raced_cache = unique_ptr_CachedData::new_157();
        let _raced_cache = rt::guard(&raw mut raced_cache);
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
            let _scope = rt::guard(scope);
            let i_isolate =
                DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
            let mut default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"http://example.com/race.js".as_ptr(),
                )),
            );
            let _default_origin = rt::guard(&raw mut default_origin);
            let mut heap_name_cache = unique_ptr_CachedData::new_157();
            let _heap_name_cache = rt::guard(&raw mut heap_name_cache);
            // 1. Flush G's eagerly-compiled bytecode and recompile G lazily so
            // Parser::DoParseFunction pushes "G" as enclosing name, giving copyWithin a
            // mutable heap-allocated inferred name ("G.copyWithin") in the code cache.
            {
                let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
                let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::NewString(&raw mut (*this).base.base, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource.p() as *const i8), &raw mut origin));
                rt::check!(
                    !Script::Run(
                        Local::<Script>::op_arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .IsEmpty(),
                    V8_Fatal,
                    c"!script->Run(context()).IsEmpty()"
                );
                let g_val = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&DeserializeTest::context(
                        &raw mut (*this).base.base,
                    )))),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                        &raw mut (*this).base.base,
                        c"G".as_ptr(),
                    )),
                ));
                rt::check!(
                    Value::IsFunction(Local::<Value>::op_arrow(&raw const g_val)),
                    V8_Fatal,
                    c"g_val->IsFunction()"
                );
                SharedFunctionInfo::EnsureOldForTesting(MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(
                    g_val.v8_As_const_432_fa655::<Function>(),
                ));
                {
                    rt::local!(no_css, DisableConservativeStackScanningScopeForTesting);
                    DisableConservativeStackScanningScopeForTesting::ctor(
                        no_css,
                        crate::src::execution::isolate::Isolate::heap(i_isolate),
                    );
                    let _no_css = rt::guard(no_css);
                    InvokeMajorGC(i_isolate);
                    InvokeMajorGC(i_isolate);
                }
                let inner_val = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"G".as_ptr());
                rt::check!(
                    Value::IsFunction(Local::<Value>::op_arrow(&raw const inner_val)),
                    V8_Fatal,
                    c"inner_val->IsFunction()"
                );
                let inner_fn = inner_val.v8_As_const_432_fa655::<Function>();
                rt::check!(
                    !Function::Call(
                        Local::<Function>::op_arrow(&raw const inner_fn),
                        DeserializeTest::context(&raw mut (*this).base.base),
                        Local::<Value>::new_T_373::<Primitive>(Undefined(DeserializeTest::isolate(
                            &raw mut (*this).base.base
                        ))),
                        0,
                        std::ptr::null_mut::<Local<Value>>()
                    )
                    .IsEmpty(),
                    V8_Fatal,
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                let inner_sfi = MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(inner_fn);
                rt::check!(
                    SharedFunctionInfo::HasScopeInfo(inner_sfi.op_arrow()),
                    V8_Fatal,
                    c"inner_sfi->HasScopeInfo()"
                );
                rt::check!(
                    ScopeInfo::HasInferredFunctionName(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow()),
                    V8_Fatal,
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred = Tagged_Object::new_TaggedImpl_1_usize(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow())
                        .base
                        .base,
                );
                rt::check!(IsString(inferred), V8_Fatal, c"i::IsString(inferred)");
                rt::check!(
                    !HeapLayout::InReadOnlySpace(Cast_HeapObject_Object_Tagged(
                        inferred,
                        SourceLocation::CurrentIfDebug()
                    )),
                    V8_Fatal,
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                unique_ptr_CachedData::reset_CachedData_ptr(
                    &raw mut heap_name_cache,
                    ScriptCompiler::CreateCodeCache(Script::GetUnboundScript(Local::<Script>::op_arrow(
                        &raw const script,
                    ))),
                );
            }
            CompilationCache::Clear(crate::src::execution::isolate::Isolate::compilation_cache(i_isolate));
            // 2. Compile the same script fresh so G is eagerly parsed without pushing
            // "G" as enclosing name, leaving copyWithin's
            // ScopeInfo::inferred_function_name as the non-root ReadOnlySpace string
            // "copyWithin".
            let mut kept_inner_fn = Global::<Function>::new();
            let _kept_inner_fn = rt::guard(&raw mut kept_inner_fn);
            {
                let _handle_scope_2 =
                    rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
                let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::NewString(&raw mut (*this).base.base, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource.p() as *const i8), &raw mut origin));
                rt::check!(
                    !Script::Run(
                        Local::<Script>::op_arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .IsEmpty(),
                    V8_Fatal,
                    c"!script->Run(context()).IsEmpty()"
                );
                let inner_val = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"G".as_ptr());
                rt::check!(
                    Value::IsFunction(Local::<Value>::op_arrow(&raw const inner_val)),
                    V8_Fatal,
                    c"inner_val->IsFunction()"
                );
                let inner_fn = inner_val.v8_As_const_432_fa655::<Function>();
                rt::check!(
                    !Function::Call(
                        Local::<Function>::op_arrow(&raw const inner_fn),
                        DeserializeTest::context(&raw mut (*this).base.base),
                        Local::<Value>::new_T_373::<Primitive>(Undefined(DeserializeTest::isolate(
                            &raw mut (*this).base.base
                        ))),
                        0,
                        std::ptr::null_mut::<Local<Value>>()
                    )
                    .IsEmpty(),
                    V8_Fatal,
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                PersistentBase::<Function>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut kept_inner_fn.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &raw const inner_fn,
                );
                let inner_sfi = MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(inner_fn);
                rt::check!(
                    SharedFunctionInfo::HasScopeInfo(inner_sfi.op_arrow()),
                    V8_Fatal,
                    c"inner_sfi->HasScopeInfo()"
                );
                rt::check!(
                    ScopeInfo::HasInferredFunctionName(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow()),
                    V8_Fatal,
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred = Tagged_Object::new_TaggedImpl_1_usize(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow())
                        .base
                        .base,
                );
                rt::check!(IsString(inferred), V8_Fatal, c"i::IsString(inferred)");
                rt::check!(
                    HeapLayout::InReadOnlySpace(Cast_HeapObject_Object_Tagged(
                        inferred,
                        SourceLocation::CurrentIfDebug()
                    )),
                    V8_Fatal,
                    c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                // Age all compiled SFIs so top-level and o.copyWithin flush bytecode
                // while o.copyWithin retains its ScopeInfo (and old_script stays in the
                // compilation cache).
                let old_script =
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<crate::src::objects::script::Script>(
                        SharedFunctionInfo::script(
                            MergeDeserializedCodeTest::GetSharedFunctionInfo_Script(script).op_arrow(),
                        ),
                        SourceLocation::CurrentIfDebug(),
                    );
                let mut k: u32 = 0;
                while k < *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    crate::src::objects::script::Script::infos(old_script.op_arrow()).op_arrow()
                        as *const FixedArrayBase,
                )) {
                    let mut ho = Tagged_HeapObject::new();
                    if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::internal_get_u32_const_15473(
                        crate::src::objects::script::Script::infos(old_script.op_arrow()).op_arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        k,
                    )
                    .base
                    .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(&raw mut ho)
                        && Is_SharedFunctionInfo_HeapObject(ho)
                    {
                        let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                            ho,
                            SourceLocation::CurrentIfDebug(),
                        );
                        if SharedFunctionInfo::is_compiled(sfi.op_arrow()) {
                            SharedFunctionInfo::EnsureOldForTesting(sfi);
                        }
                    }
                    k = k.wrapping_add(1);
                }
            }
            {
                rt::local!(no_css, DisableConservativeStackScanningScopeForTesting);
                DisableConservativeStackScanningScopeForTesting::ctor(
                    no_css,
                    crate::src::execution::isolate::Isolate::heap(i_isolate),
                );
                let _no_css_2 = rt::guard(no_css);
                InvokeMajorGC(i_isolate);
                InvokeMajorGC(i_isolate);
            }
            // 3. Start background code-cache deserialization and set up the merge task
            // against old_script (whose top-level SFI is flushed).
            rt::local!(deserialize_thread, DeserializeThread);
            DeserializeThread::ctor(
                deserialize_thread,
                ScriptCompiler::StartConsumingCodeCache(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    make_unique_CachedData_0(
                        (*heap_name_cache.op_arrow()).data,
                        (*heap_name_cache.op_arrow()).length,
                        ScriptCompiler_CachedData::BufferNotOwned,
                    ),
                ),
            );
            let _deserialize_thread = rt::guard(deserialize_thread);
            rt::check!(Thread::Start(deserialize_thread as *mut Thread), V8_Fatal, c"deserialize_thread.Start()");
            Thread::Join(deserialize_thread as *mut Thread);
            let mut task = DeserializeThread::TakeTask(deserialize_thread);
            let _task = rt::guard(&raw mut task);
            ScriptCompiler_ConsumeCodeCacheTask::SourceTextAvailable(task.op_arrow(), DeserializeTest::isolate(&raw mut (*this).base.base), DeserializeTest::NewString(&raw mut (*this).base.base, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource.p() as *const i8), &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin));
            rt::check!(
                ScriptCompiler_ConsumeCodeCacheTask::ShouldMergeWithExistingScript(task.op_arrow()),
                V8_Fatal,
                c"task->ShouldMergeWithExistingScript()"
            );
            // 4. Recompile top-level and G on old_script so CreateCodeCache will
            // serialize old_script -> G -> o.copyWithin's SFI -> ScopeInfo, while
            // o.copyWithin itself remains uncompiled with its ReadOnlySpace
            // inferred_function_name.
            let mut script_for_cache = Global::<UnboundScript>::new();
            let _script_for_cache = rt::guard(&raw mut script_for_cache);
            {
                let _handle_scope_3 =
                    rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin);
                let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::NewString(&raw mut (*this).base.base, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource.p() as *const i8), &raw mut origin));
                rt::check!(
                    !Script::Run(
                        Local::<Script>::op_arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .IsEmpty(),
                    V8_Fatal,
                    c"!script->Run(context()).IsEmpty()"
                );
                let inner_val = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"G".as_ptr());
                rt::check!(
                    Value::IsFunction(Local::<Value>::op_arrow(&raw const inner_val)),
                    V8_Fatal,
                    c"inner_val->IsFunction()"
                );
                PersistentBase::<UnboundScript>::v8_Reset_Isolate_ptr_T_465_379b9(
                    &raw mut script_for_cache.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &Script::GetUnboundScript(Local::<Script>::op_arrow(&raw const script)),
                );
                let inner_sfi =
                    MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(PersistentBase::<Function>::Get(
                        &raw const kept_inner_fn.base,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    ));
                rt::check!(
                    !SharedFunctionInfo::HasBytecodeArray(inner_sfi.op_arrow()),
                    V8_Fatal,
                    c"!inner_sfi->HasBytecodeArray()"
                );
                rt::check!(
                    SharedFunctionInfo::HasScopeInfo(inner_sfi.op_arrow()),
                    V8_Fatal,
                    c"inner_sfi->HasScopeInfo()"
                );
                rt::check!(HeapLayout::InReadOnlySpace(internal_Cast_T_SourceLocation_520_97cd9::<internal_Union_e13b5<crate::src::objects::string::String_, crate::src::objects::oddball::Undefined>>(ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow()), SourceLocation::CurrentIfDebug())), V8_Fatal, c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>( inner_sfi->scope_info()->inferred_function_name()))");
            }
            // 5. Run CreateCodeCache on the main thread while pausing right before
            // OutputRawData copies ScopeInfo raw bytes, and execute the background
            // merge (which mutates ScopeInfo::inferred_function_name to the heap string
            // "G.copyWithin") during that pause.
            {
                rt::local!(manual_gc_scope, ManualGCScope);
                ManualGCScope::ctor(manual_gc_scope, i_isolate);
                let _manual_gc_scope = rt::guard(manual_gc_scope);
                rt::local!(armed, Semaphore);
                Semaphore::ctor(armed, 0);
                let _armed = rt::guard(armed);
                rt::local!(merge_thread, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread);
                MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread::ctor(merge_thread, task.get(), armed);
                let _merge_thread = rt::guard(merge_thread);
                rt::check!(Thread::Start(merge_thread as *mut Thread), V8_Fatal, c"merge_thread.Start()");
                Semaphore::Wait(armed);
                {
                    let _handle_scope_4 =
                        rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                    unique_ptr_CachedData::reset_CachedData_ptr(
                        &raw mut raced_cache,
                        ScriptCompiler::CreateCodeCache(PersistentBase::<UnboundScript>::Get(
                            &raw const script_for_cache.base,
                            DeserializeTest::isolate(&raw mut (*this).base.base),
                        )),
                    );
                }
                Thread::Join(merge_thread as *mut Thread);
            }
            // Verify the background merge actually overwrote inferred_function_name
            // with the mutable heap string "G.copyWithin".
            {
                let _handle_scope_5 =
                    rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let inner_sfi =
                    MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(PersistentBase::<Function>::Get(
                        &raw const kept_inner_fn.base,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    ));
                let inferred = Tagged_Object::new_TaggedImpl_1_usize(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow())
                        .base
                        .base,
                );
                rt::check!(IsString(inferred), V8_Fatal, c"i::IsString(inferred)");
                rt::check!(
                    !HeapLayout::InReadOnlySpace(Cast_HeapObject_Object_Tagged(
                        inferred,
                        SourceLocation::CurrentIfDebug()
                    )),
                    V8_Fatal,
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
            }
            rt::check!(!raced_cache.get().is_null(), V8_Fatal, c"(raced_cache.get()) != nullptr");
        }
        // 6. Isolate 1 (and its heap string "G.copyWithin") is now disposed.
        // Deserialize raced_cache in a fresh Isolate 2 and verify ScopeInfo is
        // valid and passes heap verification.
        {
            rt::local!(scope, DeserializeTest_IsolateAndContextScope);
            DeserializeTest_IsolateAndContextScope::ctor(scope, &raw mut (*this).base.base);
            let _scope_2 = rt::guard(scope);
            let i_isolate =
                DeserializeTest::isolate(&raw mut (*this).base.base) as *mut crate::src::execution::isolate::Isolate;
            // Match the GC flags active during CreateCodeCache so the code-cache flag
            // hash check succeeds.
            rt::local!(manual_gc_scope, ManualGCScope);
            ManualGCScope::ctor(manual_gc_scope, i_isolate);
            let _manual_gc_scope_2 = rt::guard(manual_gc_scope);
            let mut default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::new_T_373::<String_>(DeserializeTest::NewString(
                    &raw mut (*this).base.base,
                    c"http://example.com/race.js".as_ptr(),
                )),
            );
            let _default_origin_2 = rt::guard(&raw mut default_origin);
            let _handle_scope_6 = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(DeserializeTest::NewString(&raw mut (*this).base.base, MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource.p() as *const i8), &PersistentScriptOrigin::AsScriptOrigin(&raw const default_origin), unique_ptr_CachedData::release(&raw mut raced_cache), std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>());
            let _source = rt::guard(&raw mut source);
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::kConsumeCodeCache,
                ScriptCompiler::kNoCacheNoReason,
            ));
            rt::check!(
                !(*ScriptCompiler_Source::GetCachedData(&raw const source)).rejected,
                V8_Fatal,
                c"!source.GetCachedData()->rejected"
            );
            rt::check!(
                !Script::Run(
                    Local::<Script>::op_arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .IsEmpty(),
                V8_Fatal,
                c"!script->Run(context()).IsEmpty()"
            );
            let inner_val = DeserializeTest::RunGlobalFunc(&raw mut (*this).base.base, c"G".as_ptr());
            rt::check!(
                Value::IsFunction(Local::<Value>::op_arrow(&raw const inner_val)),
                V8_Fatal,
                c"inner_val->IsFunction()"
            );
            let inner_fn = inner_val.v8_As_const_432_fa655::<Function>();
            let inner_sfi = MergeDeserializedCodeTest::GetSharedFunctionInfo_Function(inner_fn);
            rt::check!(SharedFunctionInfo::HasScopeInfo(inner_sfi.op_arrow()), V8_Fatal, c"inner_sfi->HasScopeInfo()");
            rt::check!(
                ScopeInfo::HasInferredFunctionName(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow()),
                V8_Fatal,
                c"inner_sfi->scope_info()->HasInferredFunctionName()"
            );
            let inferred = Tagged_Object::new_TaggedImpl_1_usize(
                ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.op_arrow()).op_arrow())
                    .base
                    .base,
            );
            rt::check!(IsString(inferred), V8_Fatal, c"i::IsString(inferred)");
            let mut name_cstr = crate::src::objects::string::String_::ToCString(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<crate::src::objects::string::String_>(
                    inferred,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                std::ptr::null_mut::<usize>(),
            );
            let _name_cstr = rt::guard(&raw mut name_cstr);
            let name_view = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name_cstr.get());
            rt::check!(
                op_eq_i8_char_traits_i8_1(
                    name_view,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"G.copyWithin".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData
                    }
                ) || op_eq_i8_char_traits_i8_1(
                    name_view,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"copyWithin".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData
                    }
                ),
                V8_Fatal,
                c"name_view == \"G.copyWithin\" || name_view == \"copyWithin\""
            );
            let stack_val = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
                Local::<Function>::op_arrow(&raw const inner_fn),
                DeserializeTest::context(&raw mut (*this).base.base),
                Local::<Value>::new_T_373::<Primitive>(Undefined(DeserializeTest::isolate(&raw mut (*this).base.base))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ));
            rt::check!(
                Value::IsString(Local::<Value>::op_arrow(&raw const stack_val)),
                V8_Fatal,
                c"stack_val->IsString()"
            );
        }
    }
}

pub static MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_test_info_()
{
    *MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2636);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConcurrentScopeInfoMutationDuringCodeCacheSerialization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1702,
                );
                t_2.live()
            },
            GetTypeId_MergeDeserializedCodeTest(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1702,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1702,
            ),
            unique_ptr_2636::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test,
                    >,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test,
                >::internal_new_9a12c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MergeDeserializedCodeTest::dtor(this as *mut MergeDeserializedCodeTest); }
}

pub static MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_kSource: rt::Const<[i8; 189]> = rt::Const::new(rt::chars(b"var G;\n(function setG(fn) { G = fn; })(\n  (function G() {\n    return {\n      copyWithin: function() {\n        eval('');\n        return new Error().stack;\n      }\n    }.copyWithin;\n  })\n);\n"));

/// 5. Run CreateCodeCache on the main thread while pausing right before
/// OutputRawData copies ScopeInfo raw bytes, and execute the background
/// merge (which mutates ScopeInfo::inferred_function_name to the heap string
/// "G.copyWithin") during that pause.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread
{
    pub base: Thread,
    pub task_: *mut ScriptCompiler_ConsumeCodeCacheTask,
    pub armed_: *mut Semaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread_vtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread),
    pub Run: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread),
    pub Dispatch: unsafe fn(*mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread),
}

impl rt::Destroy
    for MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread,
    ) {
        MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread::dtor(this)
    }
}

pub static MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread_VTABLE: rt::Const<(rt::VTable<MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread_vtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread_vtable { destroy: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread::dtor, delete: |p0| unsafe {
        MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread::dtor(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, Run: MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread::Run, NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) }, Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) } } },
));

impl MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ConsumeCodeCacheTask, armed: *mut Semaphore) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"RaceMergeThread".as_ptr(), 0));
        (*this).base.vptr = &raw const MergeDeserializedCodeTest_ConcurrentScopeInfoMutationDuringCodeCacheSerialization_Test_TestBody_RaceMergeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = task;
        (*this).armed_ = armed;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            SynchronizationPointSupport::RequestBlockAt(
                SynchronizationPointSupport::Get(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"SerializerOutputRawDataScopeInfo".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
                TimeDelta::FromSeconds(10),
            );
        }
        Semaphore::Signal((*this).armed_);
        rt::check!(SynchronizationPointSupport::WaitUntilBlocked(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SerializerOutputRawDataScopeInfo".as_ptr(), __size_: 32, _of: std::marker::PhantomData }, TimeDelta::FromSeconds(10)), V8_Fatal, c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"SerializerOutputRawDataScopeInfo\", base::TimeDelta::FromSeconds(10))");
        ScriptCompiler_ConsumeCodeCacheTask::MergeWithExistingScript((*this).task_);
        rt::check!(
            SynchronizationPointSupport::Resume(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SerializerOutputRawDataScopeInfo".as_ptr(),
                    __size_: 32,
                    _of: std::marker::PhantomData
                }
            ),
            V8_Fatal,
            c"base::SynchronizationPointSupport::Get()->Resume( \"SerializerOutputRawDataScopeInfo\")"
        );
    }
}
