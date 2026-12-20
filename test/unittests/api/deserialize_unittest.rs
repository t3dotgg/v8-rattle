// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/deserialize-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask};
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::is;
use crate::src::objects::scope_info::ScopeInfo;
#[cfg(feature = "testing")]
use crate::test_::common::flag_utils::FlagScope;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestInfo};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::lib::format::{BasicFormatStringI8, format};
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string;
#[cfg(feature = "unittests")]
use crate::lib::memory::{
    ConstructWithTask, UniquePtrDeserializeTestDeserializeKeepsApiSourceMapURLTest,
    UniquePtrDeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest,
    UniquePtrDeserializeTestDeserializeLongMagicCommentsTest,
    UniquePtrDeserializeTestDeserializeRejectsDifferentSourceTest, UniquePtrDeserializeTestDeserializeTest,
    UniquePtrDeserializeTestOffThreadDeserializeLongMagicCommentsTest,
    UniquePtrDeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
    UniquePtrDeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest,
    UniquePtrDeserializeTestOffThreadDeserializeTest,
    UniquePtrMergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest,
    UniquePtrMergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest,
    UniquePtrMergeDeserializedCodeTestMainThreadReMergeTest, UniquePtrMergeDeserializedCodeTestMergeBasicTest,
    UniquePtrMergeDeserializedCodeTestMergeBasicWithFlushingTest,
    UniquePtrMergeDeserializedCodeTestMergeBasicWithLateFlushingTest,
    UniquePtrMergeDeserializedCodeTestMergeIntoFlushedSFIsTest,
    UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest,
    UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest,
    UniquePtrMergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
    UniquePtrMergeDeserializedCodeTestMergeWithNoFollowUpWorkTest,
    UniquePtrMergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest,
    UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
    UniquePtrMergeDeserializedCodeTestRegress1360024Test,
    UniquePtrMergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest, make_unique_consume_code_cache_task,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorCachedData, VectorConsumeCodeCacheTask, VectorDeserializeThread, VectorFunction, VectorMergeThread,
};
#[cfg(feature = "unittests")]
use crate::src::base::logging::{cmp_eq_impl_local_2, cmp_eq_impl_maybe_object};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::make_unique_0_cached_data;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_deserialize_test, get_type_id_merge_deserialized_code_test,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::test_utils::{CountersMode, IsolateWrapper, TestWithPlatform};
#[cfg(not(feature = "libv8.so"))]
use crate::imports::strcmp;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{Context, ExtensionConfiguration};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_function::Function;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::IsolateScope;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_microtask_queue::MicrotaskQueue;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::{Integer, NewStringType, String, Utf8Value, undefined};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_script::{
    BufferPolicy, Module, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, UnboundScript,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::format::basic_format_string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{UniquePtrArray_2, make_unique};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::{add, add_str, add_str_string};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::eq;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{
    check_4, check_eq, check_eq_4, check_not_null, check_null, cmp_eq_impl_i32_lhs, cmp_eq_impl_tagged, v8_fatal,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::SafeHeapObjectSize;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::one_byte_vector_with_length;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::compilation_cache::CompilationCache;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{AllocationHint, AllocationType, HeapObjectReferenceType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging;
#[cfg(not(feature = "libv8.so"))]
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
#[cfg(not(feature = "libv8.so"))]
use crate::src::handles::handles::{Handle, handle};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory::Factory;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::factory_base::FactoryBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap_layout::HeapLayout;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::{objects, script};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::bytecode_array::BytecodeArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast_tagged_union};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::feedback_vector::FeedbackMetadata;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, WeakFixedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::fixed_array_base::FixedArrayBase;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::heap_object::{HeapObject, is_seq_one_byte_string, is_seq_string, is_sliced_string, is_string};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_function::JSFunction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_objects::JSReceiver;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsSharedFunctionInfo};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::oddball::Undefined;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::shared_function_info::SharedFunctionInfo;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::string::{EqualityType, SlicedString};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak, make_weak_or_smi};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::trusted_object::TrustedObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::union::{MaybeObject, Union};
#[cfg(not(feature = "libv8.so"))]
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::isolate::IsolateForSandbox;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, invoke_major_gc};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::libc__::src::src::string::to_string;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTest {
    pub base: TestWithPlatform,
    pub isolate: *mut Isolate,
    pub context: Global<Context>,
}

#[cfg(feature = "unittests")]
impl DeserializeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(DESERIALIZE_TEST_VTABLE);
        (*this).isolate = std::ptr::null_mut::<Isolate>();
        (*this).context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DESERIALIZE_TEST_VTABLE);
        Global::<Context>::destroy(&raw mut (*this).context);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateAndContextScope {
    pub test: *mut DeserializeTest,
    pub isolate_wrapper: IsolateWrapper,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
}

#[cfg(feature = "unittests")]
impl IsolateAndContextScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, test: *mut DeserializeTest) {
        (*this).test = test;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
        (*this).isolate_scope = IsolateScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper));
        (*this).handle_scope = HandleScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper));
        check_null!((*test).isolate, c"(test->isolate_) == nullptr");
        check!((*test).context.base.base.is_empty(), c"test->context_.IsEmpty()");
        (*test).isolate = IsolateWrapper::isolate(&raw const (*this).isolate_wrapper);
        let context = Context::make(
            (*test).isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*test).context.base,
            (*test).isolate,
            &raw const context,
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*(*this).test).context.base,
            (*(*this).test).isolate,
        )));
        (*(*this).test).isolate = std::ptr::null_mut::<Isolate>();
        PersistentBase::<Context>::reset(&raw mut (*(*this).test).context.base);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for IsolateAndContextScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateAndContextScope) { IsolateAndContextScope::destroy(this) }
}

#[cfg(feature = "unittests")]
impl DeserializeTest {
    #[inline]
    pub unsafe fn new_string(this: *mut Self, val: *const i8) -> Local<String> {
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            Self::isolate(this),
            val,
            NewStringType::Normal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn run_global_func(this: *mut Self, name: *const i8) -> Local<Value> {
        let func_val = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&Self::context(this)))),
            Self::context(this),
            Local::<Value>::from_local(Self::new_string(this, name)),
        ));
        check!(Value::is_function(Local::<Value>::arrow(&raw const func_val)), c"func_val->IsFunction()");
        let func = Local::<Function>::cast(func_val);
        MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const func),
            Self::context(this),
            Local::<Value>::from_local_primitive(undefined(Self::isolate(this))),
            0,
            std::ptr::null_mut::<Local<Value>>(),
        ))
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).context.base, (*this).isolate)
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<DeserializeTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestVtable {
        destroy: DeserializeTest::destroy,
        delete: |p0| unsafe {
            DeserializeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Check that deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    source_code,
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Deserialize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                84,
            ))
            .0,
            get_type_id_deserialize_test(),
            SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrDeserializeTestDeserializeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DeserializeTestDeserializeTest>,
                    UniquePtrDeserializeTestDeserializeTest,
                >(
                    TestFactoryImpl::<DeserializeTestDeserializeTest>::new_deserialize_test_deserialize_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) = rt::table!(DESERIALIZE_TEST_DESERIALIZE_TEST_VTABLE);
        // Check that deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_TEST_VTABLE: rt::Const<(rt::VTable<DeserializeTestDeserializeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeTestDeserializeTestVtable {
            destroy: DeserializeTestDeserializeTest::destroy,
            delete: |p0| unsafe {
                DeserializeTestDeserializeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeserializeTestDeserializeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Check that deserialization with a different script rejects the cache but
/// still works via standard compilation.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeRejectsDifferentSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeRejectsDifferentSourceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            // The source hash is based on the source length, so have to make sure that
            // this is different here.
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function bar() { return 142; }".as_ptr());
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    source_code,
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 142),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_rejects_different_source_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DeserializeRejectsDifferentSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                119,
            ))
            .0,
            get_type_id_deserialize_test(),
            SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrDeserializeTestDeserializeRejectsDifferentSourceTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DeserializeTestDeserializeRejectsDifferentSourceTest>,
                    UniquePtrDeserializeTestDeserializeRejectsDifferentSourceTest,
                >(TestFactoryImpl::<
                    DeserializeTestDeserializeRejectsDifferentSourceTest,
                >::new_deserialize_test_deserialize_rejects_different_source_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeRejectsDifferentSourceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE);
        // Check that deserialization with a different script rejects the cache but
        // still works via standard compilation.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeRejectsDifferentSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest),
    pub setup:
        unsafe fn(*mut DeserializeTestDeserializeRejectsDifferentSourceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeRejectsDifferentSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestDeserializeRejectsDifferentSourceTestVtable {
        destroy: DeserializeTestDeserializeRejectsDifferentSourceTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestDeserializeRejectsDifferentSourceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestDeserializeRejectsDifferentSourceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThread {
    pub base: Thread,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

impl DeserializeThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DeserializeThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DESERIALIZE_THREAD_VTABLE);
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::destroy_2::<()>(
            &raw mut (*this).task,
        );
        Thread::destroy(this as *mut Thread);
    }
}

rt::forward!(DeserializeThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DeserializeThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ConsumeCodeCacheTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"DeserializeThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(DESERIALIZE_THREAD_VTABLE);
        (*this).task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_p(task);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ConsumeCodeCacheTask::run((*this).task.arrow()); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn take_task(this: *mut Self) -> unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>> {
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new_move(&raw mut (*this).task)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeThreadVtable {
    pub destroy: unsafe fn(*mut DeserializeThread),
    pub delete: unsafe fn(*mut DeserializeThread),
    pub run: unsafe fn(*mut DeserializeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeserializeThread),
    pub dispatch: unsafe fn(*mut DeserializeThread),
}

impl rt::Destroy for DeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeThread) { DeserializeThread::destroy(this) }
}

pub static DESERIALIZE_THREAD_VTABLE: rt::Const<(rt::VTable<DeserializeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeThreadVtable {
            destroy: DeserializeThread::destroy,
            delete: |p0| unsafe {
                DeserializeThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DeserializeThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[cfg(feature = "unittests")]
rt::forward!(DeserializeThread as ConstructWithTask: construct(this: *mut Self, task: *mut ConsumeCodeCacheTask) = Self::construct);

/// Check that off-thread deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_0_cached_data(
                        (*cached_data.arrow()).data,
                        (*cached_data.arrow()).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    source_code,
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                        &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0
                    )
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OffThreadDeserialize".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 170)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 170), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 170), UniquePtrDeserializeTestOffThreadDeserializeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestOffThreadDeserializeTest>, UniquePtrDeserializeTestOffThreadDeserializeTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeTest>::new_deserialize_test_off_thread_deserialize_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) = rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_VTABLE);
        // Check that off-thread deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest),
    pub setup: unsafe fn(*mut DeserializeTestOffThreadDeserializeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestOffThreadDeserializeTestVtable {
        destroy: DeserializeTestOffThreadDeserializeTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestOffThreadDeserializeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestOffThreadDeserializeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
pub unsafe fn long_magic_comment_value(ret: *mut string) {
    format(
        ret,
        BasicFormatStringI8 { __str: string_view::of(c"data:application/json;base64,{:A>2000}") },
        rt::EMPTY.as_ptr() as *const [i8; 1],
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn source_with_long_magic_comments(ret: *mut string, mut body: string_view) {
    {
        rt::temp!(t, string);
        crate::lib::format::format::<*mut string_view, string, string_view, string>(
            ret,
            basic_format_string::<*mut string_view, string> {
                __str: string_view::of(c"{0}\n//# sourceURL={1}\n//# sourceMappingURL={1}\n//# debugId={1}\n"),
                _of: std::marker::PhantomData,
            },
            &raw mut body,
            {
                long_magic_comment_value(t.p());
                t.live()
            },
        );
    }
}

/// Compiled scripts have the source map URL magic comment value as a slice of
/// the source (the source URL and debug ID are sequential copies). The code
/// cache contains it as a sequential string, since the slice could not be
/// deserialized off-thread, where the source is not available.
#[cfg(feature = "unittests")]
pub unsafe fn check_long_magic_comment_values(isolate: *mut Isolate, script: Local<Script>, expect_slices: bool) {
    let i_isolate = isolate as *mut isolate::Isolate;
    let i_script = DirectHandle::<script::Script>::with_object(
        cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(SharedFunctionInfo::script(
            Utils::open_direct_handle_unbound_script(Local::<UnboundScript>::deref(&Script::get_unbound_script(
                Local::<Script>::arrow(&raw const script),
            )))
            .arrow()
            .arrow()
            .arrow(),
        )),
        i_isolate,
    );
    rt::object!(string, value = long_magic_comment_value());
    // The source URL and debug ID are always sequential strings.
    let copied_fields: [TaggedObject; 2] = [
        TaggedObject::from_tagged_impl(script::Script::source_url(i_script.arrow().arrow().arrow()).base.base),
        TaggedObject::from_tagged_impl(script::Script::debug_id(i_script.arrow().arrow().arrow()).base.base),
    ];
    for field in rt::values_in(&raw const copied_fields) {
        check!(is_seq_string(field), c"i::IsSeqString(field)");
        check!(
            crate::src::objects::string::String::is_equal_to::<u8, { EqualityType::WholeString as i32 }>(
                cast::<
                    TaggedObject,
                    Tagged<crate::src::objects::string::String>,
                    crate::src::objects::string::String,
                    objects::Object,
                >(field)
                .arrow(),
                one_byte_vector_with_length(string::data_mut(value), string::size(value))
            ),
            c"i::Cast<i::String>(field)->IsEqualTo( base::OneByteVector(value.data(), value.size()))"
        );
    }
    let source_mapping_url = script::Script::source_mapping_url(i_script.arrow().arrow().arrow());
    check_eq_4!(
        expect_slices,
        is_sliced_string(source_mapping_url),
        c"expect_slices == i::IsSlicedString(source_mapping_url)"
    );
    if expect_slices {
        let _cmp = cmp_eq_impl_string(
            SlicedString::parent(
                cast::<TaggedObject, Tagged<SlicedString>, SlicedString, objects::Object>(source_mapping_url).arrow(),
            ),
            script::Script::source(i_script.arrow().arrow().arrow()),
        );
        rt::check!(_cmp, v8_fatal, c"i::Cast<i::SlicedString>(source_mapping_url)->parent() == i_script->source()");
    }
    check!(
        crate::src::objects::string::String::is_equal_to::<u8, { EqualityType::WholeString as i32 }>(
            cast::<
                TaggedObject,
                Tagged<crate::src::objects::string::String>,
                crate::src::objects::string::String,
                objects::Object,
            >(source_mapping_url)
            .arrow(),
            one_byte_vector_with_length(string::data_mut(value), string::size(value))
        ),
        c"i::Cast<i::String>(source_mapping_url) ->IsEqualTo(base::OneByteVector(value.data(), value.size()))"
    );
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_long_magic_comments_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeserializeLongMagicComments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 257)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 257), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 257), UniquePtrDeserializeTestDeserializeLongMagicCommentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestDeserializeLongMagicCommentsTest>, UniquePtrDeserializeTestDeserializeLongMagicCommentsTest>(TestFactoryImpl::<DeserializeTestDeserializeLongMagicCommentsTest>::new_deserialize_test_deserialize_long_magic_comments_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) = rt::table!(DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeLongMagicCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestDeserializeLongMagicCommentsTestVtable {
        destroy: DeserializeTestDeserializeLongMagicCommentsTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestDeserializeLongMagicCommentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestDeserializeLongMagicCommentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_0_cached_data(
                        (*cached_data.arrow()).data,
                        (*cached_data.arrow()).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                        &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0
                    )
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_long_magic_comments_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OffThreadDeserializeLongMagicComments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 286)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 286), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 286), UniquePtrDeserializeTestOffThreadDeserializeLongMagicCommentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestOffThreadDeserializeLongMagicCommentsTest>, UniquePtrDeserializeTestOffThreadDeserializeLongMagicCommentsTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeLongMagicCommentsTest>::new_deserialize_test_off_thread_deserialize_long_magic_comments_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeLongMagicCommentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest),
    pub setup:
        unsafe fn(*mut DeserializeTestOffThreadDeserializeLongMagicCommentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_LONG_MAGIC_COMMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestOffThreadDeserializeLongMagicCommentsTestVtable {
        destroy: DeserializeTestOffThreadDeserializeLongMagicCommentsTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestOffThreadDeserializeLongMagicCommentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestOffThreadDeserializeLongMagicCommentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The source is two-byte, but the magic comment values are one-byte. The
        // values are two-byte slices of the source, but should be cached (and
        // deserialized) as one-byte strings.
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text =
                source_with_long_magic_comments(string_view::of(c"var s = 'א';\nfunction foo() { return 42; }"))
        );
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, true);
            let i_script = DirectHandle::<script::Script>::with_object(
                cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                    SharedFunctionInfo::script(
                        Utils::open_direct_handle_unbound_script(Local::<UnboundScript>::deref(
                            &Script::get_unbound_script(Local::<Script>::arrow(&raw const script)),
                        ))
                        .arrow()
                        .arrow()
                        .arrow(),
                    ),
                ),
                DeserializeTest::isolate(this as *mut DeserializeTest) as *mut isolate::Isolate,
            );
            check!(
                crate::src::objects::string::String::is_two_byte_representation(
                    cast::<
                        TaggedUnion<Union<crate::src::objects::string::String, Undefined>>,
                        Tagged<crate::src::objects::string::String>,
                        crate::src::objects::string::String,
                        Union<crate::src::objects::string::String, Undefined>,
                    >(script::Script::source(i_script.arrow().arrow().arrow()))
                    .arrow()
                ),
                c"i::Cast<i::String>(i_script->source())->IsTwoByteRepresentation()"
            );
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            let mut t = rt::room!([bool; 2]);
            *(&raw mut t as *mut bool) = false;
            *(&raw mut t as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t);
            for off_thread in rt::values(range.begin(), range.end()) {
                rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
                rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, data = make_unique_0_cached_data((*cached_data.arrow()).data, (*cached_data.arrow()).length, BufferPolicy::BufferNotOwned));
                rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new());
                if off_thread {
                    rt::object!(
                        deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                            DeserializeTest::isolate(this as *mut DeserializeTest),
                            make_unique_0_cached_data(
                                (*cached_data.arrow()).data,
                                (*cached_data.arrow()).length,
                                BufferPolicy::BufferNotOwned
                            )
                        ))
                    );
                    check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
                    Thread::join(deserialize_thread as *mut Thread);
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::assign_move_unique_ptr(
                        &raw mut task,
                        &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0,
                    );
                }
                rt::scoped!(
                    ScriptCompilerSource,
                    source = ScriptCompilerSource::new(
                        DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                        unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut data),
                        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                            &raw mut task
                        )
                    )
                );
                let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                    DeserializeTest::context(this as *mut DeserializeTest),
                    &raw mut source,
                    ScriptCompiler::CONSUME_CODE_CACHE,
                    NoCacheReason::NoCacheNoReason,
                ));
                check!(
                    !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                    c"!source.GetCachedData()->rejected"
                );
                check_long_magic_comment_values(DeserializeTest::isolate(this as *mut DeserializeTest), script, false);
                let i_script = DirectHandle::<script::Script>::with_object(
                    cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                        SharedFunctionInfo::script(
                            Utils::open_direct_handle_unbound_script(Local::<UnboundScript>::deref(
                                &Script::get_unbound_script(Local::<Script>::arrow(&raw const script)),
                            ))
                            .arrow()
                            .arrow()
                            .arrow(),
                        ),
                    ),
                    DeserializeTest::isolate(this as *mut DeserializeTest) as *mut isolate::Isolate,
                );
                let fields: [TaggedObject; 3] = [
                    TaggedObject::from_tagged_impl(
                        script::Script::source_url(i_script.arrow().arrow().arrow()).base.base,
                    ),
                    script::Script::source_mapping_url(i_script.arrow().arrow().arrow()),
                    TaggedObject::from_tagged_impl(
                        script::Script::debug_id(i_script.arrow().arrow().arrow()).base.base,
                    ),
                ];
                for field in rt::values_in(&raw const fields) {
                    check!(is_seq_one_byte_string(field), c"i::IsSeqOneByteString(field)");
                }
            }
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_long_magic_comments_from_two_byte_source_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeserializeLongMagicCommentsFromTwoByteSource".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 324)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 324), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 324), UniquePtrDeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest>, UniquePtrDeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest>(TestFactoryImpl::<DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest>::new_deserialize_test_deserialize_long_magic_comments_from_two_byte_source_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest),
    pub setup: unsafe fn(
        *mut DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_LONG_MAGIC_COMMENTS_FROM_TWO_BYTE_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTestVtable {
        destroy: DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestDeserializeLongMagicCommentsFromTwoByteSourceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(
            string,
            source_text = source_with_long_magic_comments(string_view::of(c"function foo() { return 42; }"))
        );
        let compile = move |data: *mut CachedData| -> Local<Script> {
            rt::local!(
                origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(DeserializeTest::new_string(
                        this as *mut DeserializeTest,
                        c"origin.js".as_ptr()
                    )),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::from_local(DeserializeTest::new_string(
                        this as *mut DeserializeTest,
                        c"api.js.map".as_ptr()
                    )),
                    false,
                    false,
                    false,
                    Local::<Data>::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(this as *mut DeserializeTest, string::c_str(source_text)),
                    origin,
                    data,
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                if !data.is_null() { ScriptCompiler::CONSUME_CODE_CACHE } else { ScriptCompiler::NO_COMPILE_OPTIONS },
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                data.is_null() || !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!data || !source.GetCachedData()->rejected"
            );
            rt::object!(
                url = Utf8Value::construct(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    UnboundScript::get_source_mapping_url(Local::<UnboundScript>::arrow(&Script::get_unbound_script(
                        Local::<Script>::arrow(&raw const script)
                    )))
                )
            );
            check_eq!(
                0,
                strcmp(c"api.js.map".as_ptr(), Utf8Value::deref_mut(url)),
                c"0 == strcmp(\"api.js.map\", *url)"
            );
            script
        };
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let script: Local<Script> = compile(std::ptr::null_mut::<CachedData>());
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            compile(unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data));
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_deserialize_keeps_api_source_map_url_test_test_info() {
    *DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DeserializeKeepsApiSourceMapURL".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 384)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 384), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 384), UniquePtrDeserializeTestDeserializeKeepsApiSourceMapURLTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestDeserializeKeepsApiSourceMapURLTest>, UniquePtrDeserializeTestDeserializeKeepsApiSourceMapURLTest>(TestFactoryImpl::<DeserializeTestDeserializeKeepsApiSourceMapURLTest>::new_deserialize_test_deserialize_keeps_api_source_map_url_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestDeserializeKeepsApiSourceMapURLTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub delete: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub set_up: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub tear_down: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub test_body: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest),
    pub setup: unsafe fn(*mut DeserializeTestDeserializeKeepsApiSourceMapURLTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_DESERIALIZE_KEEPS_API_SOURCE_MAP_URL_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestDeserializeKeepsApiSourceMapURLTestVtable {
        destroy: DeserializeTestDeserializeKeepsApiSourceMapURLTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestDeserializeKeepsApiSourceMapURLTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestDeserializeKeepsApiSourceMapURLTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Check that off-thread deserialization works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    make_unique_0_cached_data(
                        (*cached_data.arrow()).data,
                        (*cached_data.arrow()).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function bar() { return 142; }".as_ptr());
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    source_code,
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                        &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0
                    )
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 142),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == v8::Integer::New(isolate(), 142)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_rejects_different_source_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"OffThreadDeserializeRejectsDifferentSource".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                417,
            ))
            .0,
            get_type_id_deserialize_test(),
            SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                417,
            ),
            SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                417,
            ),
            UniquePtrDeserializeTestOffThreadDeserializeRejectsDifferentSourceTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest>,
                        UniquePtrDeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
                    >(TestFactoryImpl::<
                        DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
                    >::new_deserialize_test_off_thread_deserialize_rejects_different_source_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE);
        // Check that off-thread deserialization works.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest),
    pub setup: unsafe fn(
        *mut DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_REJECTS_DIFFERENT_SOURCE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestOffThreadDeserializeRejectsDifferentSourceTestVtable {
        destroy: DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestOffThreadDeserializeRejectsDifferentSourceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub cached_data: *mut CachedData,
    pub task: unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>,
}

#[cfg(not(feature = "libv8.so"))]
impl DeserializeStarterThread {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(DESERIALIZE_STARTER_THREAD_VTABLE);
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::destroy_2::<()>(
            &raw mut (*this).task,
        );
        Thread::destroy(this as *mut Thread);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, cached_data: *mut CachedData) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"DeserializeStarterThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(DESERIALIZE_STARTER_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).cached_data = cached_data;
        (*this).task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            deserialize_thread =
                DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache_on_background(
                    (*this).isolate,
                    make_unique_0_cached_data(
                        (*(*this).cached_data).data,
                        (*(*this).cached_data).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::assign_move_unique_ptr(
            &raw mut (*this).task,
            &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn take_task(this: *mut Self) -> unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>> {
        unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::new_move(&raw mut (*this).task)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeStarterThreadVtable {
    pub destroy: unsafe fn(*mut DeserializeStarterThread),
    pub delete: unsafe fn(*mut DeserializeStarterThread),
    pub run: unsafe fn(*mut DeserializeStarterThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeserializeStarterThread),
    pub dispatch: unsafe fn(*mut DeserializeStarterThread),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for DeserializeStarterThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeserializeStarterThread) { DeserializeStarterThread::destroy(this) }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_STARTER_THREAD_VTABLE: rt::Const<(rt::VTable<DeserializeStarterThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeStarterThreadVtable {
            destroy: DeserializeStarterThread::destroy,
            delete: |p0| unsafe {
                DeserializeStarterThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DeserializeStarterThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

/// Check that off-thread deserialization started from a background thread works.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == Integer::New(isolate(), 42)");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        {
            rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
            rt::object!(
                deserialize_starter_thread = DeserializeStarterThread::construct(
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    cached_data.get()
                )
            );
            check!(Thread::start(deserialize_starter_thread as *mut Thread), c"deserialize_starter_thread.Start()");
            // Check that code execution works wille the DeserializeStarterThread
            // staring a ConsumeCodeCacheTask.
            let other_source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function bar() { return 21; }".as_ptr());
            let other_script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                other_source_code,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const other_script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!other_script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"bar".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 21),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"bar\") == Integer::New(isolate(), 21)");
            Thread::join(deserialize_starter_thread as *mut Thread);
            let source_code =
                DeserializeTest::new_string(this as *mut DeserializeTest, c"function foo() { return 42; }".as_ptr());
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::new(
                    source_code,
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                        &mut rt::scoped(DeserializeStarterThread::take_task(deserialize_starter_thread)).0
                    )
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"foo".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"foo\") == v8::Integer::New(isolate(), 42)");
        }
    }
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_deserialize_test_off_thread_deserialize_started_from_background_thread_test_test_info() {
    *DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DeserializeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"OffThreadDeserializeStartedFromBackgroundThread".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 489)).0, get_type_id_deserialize_test(), SuiteApiResolver::<DeserializeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 489), SuiteApiResolver::<DeserializeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 489), UniquePtrDeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest>, UniquePtrDeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest>(TestFactoryImpl::<DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest>::new_deserialize_test_off_thread_deserialize_started_from_background_thread_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_VTABLE);
        // Check that off-thread deserialization started from a background thread works.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable {
    pub destroy: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub delete: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub set_up: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub tear_down: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub test_body: unsafe fn(*mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest),
    pub setup: unsafe fn(
        *mut DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static DESERIALIZE_TEST_OFF_THREAD_DESERIALIZE_STARTED_FROM_BACKGROUND_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTestVtable {
        destroy: DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest::destroy,
        delete: |p0| unsafe {
            DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeserializeTestOffThreadDeserializeStartedFromBackgroundThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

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
    pub isolate: *mut Isolate,
    pub resource_name: Global<Value>,
}

impl PersistentScriptOrigin {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, resource_name: Local<Value>) -> Self {
        Self { isolate, resource_name: Global::<Value>::with_isolate(isolate, resource_name) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PersistentBase::<Value>::reset(&raw mut (*this).resource_name.base);
        Global::<Value>::destroy(&raw mut (*this).resource_name);
    }

    #[inline]
    pub unsafe fn as_script_origin(this: *const Self) -> ScriptOrigin {
        rt::local!(
            v = ScriptOrigin::construct(
                PersistentBase::<Value>::get(&raw const (*this).resource_name.base, (*this).isolate),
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
        *v
    }
}

impl rt::Destroy for PersistentScriptOrigin {
    #[inline(always)]
    unsafe fn destroy(this: *mut PersistentScriptOrigin) { PersistentScriptOrigin::destroy(this) }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTest {
    pub base: DeserializeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeserializeTest::construct(this as *mut DeserializeTest);
        *(this as *mut *const rt::Table) = rt::table!(MERGE_DESERIALIZED_CODE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeserializeTest::destroy(this as *mut DeserializeTest); }
}

/// Objects from the Script's object graph whose lifetimes and connectedness
/// are useful to track.
#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptObject {
    Script,
    ToplevelSfi,
    ToplevelFunctionData,
    ToplevelFeedbackMetadata,
    EagerSfi,
    EagerFunctionData,
    EagerFeedbackMetadata,
    IifeSfi,
    IifeFunctionData,
    IifeFeedbackMetadata,
    LazySfi,
    ScriptObjectsCount,
}

#[cfg(feature = "unittests")]
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptObjectFlag {
    None,
    ScriptFlag,
    ToplevelSfiFlag,
    ToplevelFunctionDataFlag = 4,
    ToplevelFeedbackMetadataFlag = 8,
    EagerSfiFlag = 16,
    EagerFunctionDataFlag = 32,
    EagerFeedbackMetadataFlag = 64,
    IifeSfiFlag = 128,
    IifeFunctionDataFlag = 256,
    IifeFeedbackMetadataFlag = 512,
    LazySfiFlag = 1024,
    AllScriptObjects = 2047,
    AllCompiledSfis = 146,
    AllSfis = 1170,
    EagerAndLazy = 1040,
    ToplevelEagerAndLazy = 1042,
    ToplevelAndEager = 18,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeThread {
    pub base: Thread,
    pub task: *mut ConsumeCodeCacheTask,
}

impl MergeThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ConsumeCodeCacheTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"MergeThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(MERGE_THREAD_VTABLE);
        (*this).task = task;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ConsumeCodeCacheTask::merge_with_existing_script((*this).task); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeThreadVtable {
    pub destroy: unsafe fn(*mut MergeThread),
    pub delete: unsafe fn(*mut MergeThread),
    pub run: unsafe fn(*mut MergeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut MergeThread),
    pub dispatch: unsafe fn(*mut MergeThread),
}

impl rt::Destroy for MergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut MergeThread) { MergeThread::destroy(this) }
}

/// The source code used in these tests.
pub static SOURCE_CODE: rt::Const<[i8; 336]> = rt::Const::new(rt::chars(b"\n    // Looks like an IIFE but isn't, to get eagerly parsed:\n    { let captured = 10;\n      var eager = (function () {\n        // Actual IIFE, also eagerly parsed:\n        return (function iife() {\n          return captured, 42;\n        })();\n      });\n      // Lazily parsed:\n      var lazy = function () { return eager(); };\n    }\n  "));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn get_shared_function_info<T: Copy, U: Copy>(function_or_script: Local<T>) -> Tagged<SharedFunctionInfo>
    where
        Utils: OpenDirectHandle<T, U>,
    {
        let i_function = cast::<DirectHandle<U>, DirectHandle<JSFunction>, JSFunction, U>(
            <Utils as OpenDirectHandle<T, U>>::open_direct_handle(Local::<T>::deref(&raw const function_or_script)),
        );
        JSFunction::shared(i_function.arrow().arrow().arrow())
    }

    #[inline]
    pub unsafe fn extract_shared_function_info_data(
        sfi: Tagged<SharedFunctionInfo>,
        i_isolate: *mut isolate::Isolate,
    ) -> TaggedObject {
        let data =
            SharedFunctionInfo::get_trusted_data(sfi.arrow(), IsolateForSandbox::new::<isolate::Isolate>(i_isolate));
        // BytecodeArrays live in trusted space and so cannot be referenced through
        // tagged/compressed pointers from e.g. a FixedArray. Instead, we need to
        // use their in-sandbox wrapper object for that purpose.
        let mut bytes = <Tagged<BytecodeArray>>::new();
        if try_cast_tagged_union::<
            Union<Smi, TrustedObject>,
            TaggedObject,
            Tagged<BytecodeArray>,
            BytecodeArray,
            CastTraitsBytecodeArray,
            (),
        >(data, &raw mut bytes)
        {
            return TaggedObject::from_tagged_impl(BytecodeArray::wrapper(bytes.arrow()).base.base);
        }
        cast::<
            TaggedUnion<Union<Smi, TrustedObject>, TaggedObject>,
            TaggedObject,
            objects::Object,
            Union<Smi, TrustedObject>,
        >(data)
    }

    #[inline]
    pub unsafe fn validate_standalone_graph_and_populate_array(
        this: *mut Self,
        toplevel_sfi: Tagged<SharedFunctionInfo>,
        array: Tagged<WeakFixedArray>,
        i_isolate: *mut isolate::Isolate,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        check!(SharedFunctionInfo::is_compiled(toplevel_sfi.arrow()), c"toplevel_sfi->is_compiled()");
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::ToplevelSfi as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                SharedFunctionInfo,
            >(make_weak::<SharedFunctionInfo>(toplevel_sfi)),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::ToplevelFunctionData as u32,
            make_weak_or_smi(Self::extract_shared_function_info_data(toplevel_sfi, i_isolate)),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::ToplevelFeedbackMetadata as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                FeedbackMetadata,
            >(make_weak::<FeedbackMetadata>(SharedFunctionInfo::feedback_metadata(toplevel_sfi.arrow()))),
            DEFAULT_MODE,
        );
        let script = cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
            SharedFunctionInfo::script(toplevel_sfi.arrow()),
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::Script as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                script::Script,
            >(make_weak::<script::Script>(script)),
            DEFAULT_MODE,
        );
        let sfis = script::Script::infos(script.arrow());
        let _cmp = cmp_eq_impl_i32_lhs::<u32>(
            *SafeHeapObjectSize::value_move(&mut FixedArrayBase::length(sfis.arrow() as *const FixedArrayBase)),
            4,
        );
        rt::check!(_cmp, v8_fatal, c"sfis->length().value() == 4");
        let _cmp = cmp_eq_impl_maybe_object::<SharedFunctionInfo>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                sfis.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                0,
            ),
            make_weak::<SharedFunctionInfo>(toplevel_sfi),
        );
        rt::check!(_cmp, v8_fatal, c"sfis->get(0) == MakeWeak(toplevel_sfi)");
        let eager = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                sfis.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                1,
            )
            .base
            .get_heap_object_assume_weak_weak(),
        );
        check_eq_4!(
            SharedFunctionInfo::is_compiled(eager.arrow()),
            eager_should_be_compiled,
            c"eager->is_compiled() == eager_should_be_compiled"
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::EagerSfi as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                SharedFunctionInfo,
            >(make_weak::<SharedFunctionInfo>(eager)),
            DEFAULT_MODE,
        );
        if eager_should_be_compiled {
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                ScriptObject::EagerFunctionData as u32,
                make_weak_or_smi(Self::extract_shared_function_info_data(eager, i_isolate)),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, ScriptObject::EagerFeedbackMetadata as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FeedbackMetadata>(make_weak::<FeedbackMetadata>(SharedFunctionInfo::feedback_metadata(eager.arrow()))), DEFAULT_MODE);
            let iife = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    sfis.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    2,
                )
                .base
                .get_heap_object_assume_weak_weak(),
            );
            check!(SharedFunctionInfo::is_compiled(iife.arrow()), c"iife->is_compiled()");
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, ScriptObject::IifeSfi as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<SharedFunctionInfo>(make_weak::<SharedFunctionInfo>(iife)), DEFAULT_MODE);
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
                array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
                ScriptObject::IifeFunctionData as u32,
                make_weak_or_smi(Self::extract_shared_function_info_data(iife, i_isolate)),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>, ScriptObject::IifeFeedbackMetadata as u32, TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<FeedbackMetadata>(make_weak::<FeedbackMetadata>(SharedFunctionInfo::feedback_metadata(iife.arrow()))), DEFAULT_MODE);
        }
        let lazy = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
            <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                sfis.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                3,
            )
            .base
            .get_heap_object_assume_weak_weak(),
        );
        check_eq_4!(
            SharedFunctionInfo::is_compiled(lazy.arrow()),
            lazy_should_be_compiled,
            c"lazy->is_compiled() == lazy_should_be_compiled"
        );
        <TaggedArrayBase<WeakFixedArray, MaybeObject>>::set_value(
            array.arrow() as *mut TaggedArrayBase<WeakFixedArray, MaybeObject>,
            ScriptObject::LazySfi as u32,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_weak::<
                SharedFunctionInfo,
            >(make_weak::<SharedFunctionInfo>(lazy)),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn age_bytecode_and_gc(
        this: *mut Self,
        sfis_to_age: ScriptObjectFlag,
        original_objects: Handle<WeakFixedArray>,
        i_isolate: *mut isolate::Isolate,
    ) {
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if (sfis_to_age as i32 & (1 << index)) == 1 << index {
                let sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        original_objects.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    )
                    .base
                    .get_heap_object_assume_weak_weak(),
                );
                SharedFunctionInfo::ensure_old_for_testing(sfi);
            }
        }
        invoke_major_gc(i_isolate);
        // A second round of GC is necessary in case incremental marking had already
        // started before the bytecode was aged.
        invoke_major_gc(i_isolate);
    }
}

impl MergeThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MergeThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }
}

pub static MERGE_THREAD_VTABLE: rt::Const<(rt::VTable<MergeThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeThreadVtable {
        destroy: MergeThread::destroy,
        delete: |p0| unsafe {
            MergeThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: MergeThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTest {
    #[inline]
    pub unsafe fn retain_objects(
        this: *mut Self,
        to_retain: ScriptObjectFlag,
        original_objects: Tagged<WeakFixedArray>,
        retained_original_objects: Tagged<FixedArray>,
        i_isolate: *mut isolate::Isolate,
    ) {
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if (to_retain as i32 & (1 << index)) == 1 << index {
                let maybe = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    original_objects.arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    index as u32,
                );
                let mut heap_object = TaggedHeapObject::new();
                if maybe.base.get_heap_object_if_weak_weak(&raw mut heap_object) {
                    <TaggedArrayBase<FixedArray, objects::Object>>::set_value(
                        retained_original_objects.arrow() as *mut TaggedArrayBase<FixedArray, objects::Object>,
                        index as u32,
                        TaggedObject::from_tagged_impl(heap_object.base),
                        DEFAULT_MODE,
                    );
                    continue;
                }
            }
            <TaggedArrayBase<FixedArray, objects::Object>>::set_value(
                retained_original_objects.arrow() as *mut TaggedArrayBase<FixedArray, objects::Object>,
                index as u32,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(i_isolate).undefined_value().base.base.base),
                DEFAULT_MODE,
            );
        }
    }

    #[inline]
    pub unsafe fn test_off_thread_merge(
        this: *mut Self,
        retained_before_background_merge: ScriptObjectFlag,
        aged_before_background_merge: ScriptObjectFlag,
        run_code_after_background_merge: bool,
        retained_after_background_merge: ScriptObjectFlag,
        aged_after_background_merge: ScriptObjectFlag,
        lazy_should_be_compiled: bool,
        eager_should_be_compiled: bool,
    ) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(this as *mut DeserializeTest));
        let i_isolate = DeserializeTest::isolate(this as *mut DeserializeTest) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(this as *mut DeserializeTest),
                Local::<Value>::from_local(DeserializeTest::new_string(
                    this as *mut DeserializeTest,
                    rt::EMPTY.as_ptr()
                ))
            )
        );
        let original_objects = FactoryBase::<Factory>::new_weak_fixed_array(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            ScriptObject::ScriptObjectsCount as u32,
            AllocationType::Young,
        );
        let retained_original_objects = FactoryBase::<Factory>::new_fixed_array(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            ScriptObject::ScriptObjectsCount as u32,
            AllocationType::Young,
            AllocationHint::new(),
        );
        let new_objects = FactoryBase::<Factory>::new_weak_fixed_array(
            isolate::Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            ScriptObject::ScriptObjectsCount as u32,
            AllocationType::Young,
        );
        rt::scoped!(Global<Script>, original_script = Global::<Script>::new());
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(this as *mut DeserializeTest)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                DeserializeTest::new_string(this as *mut DeserializeTest, SOURCE_CODE.p() as *const i8),
                &raw mut origin,
            ));
            Self::validate_standalone_graph_and_populate_array(
                this,
                Self::get_shared_function_info::<Script, JSFunction>(script),
                original_objects.deref(),
                i_isolate,
                false,
                true,
            );
            Self::retain_objects(
                this,
                retained_before_background_merge,
                original_objects.deref(),
                retained_original_objects.deref(),
                i_isolate,
            );
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
            if run_code_after_background_merge {
                // We must retain the v8::Script (a JSFunction) so we can run it later.
                PersistentBase::<Script>::reset_with_isolate(
                    &raw mut original_script.base,
                    DeserializeTest::isolate(this as *mut DeserializeTest),
                    &raw const script,
                );
                // It doesn't make any sense to configure a test case which says it
                // doesn't want to retain the toplevel SFI but does want to run the
                // script later.
                check_4!(
                    retained_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32,
                    c"retained_before_background_merge & kToplevelSfiFlag"
                );
            }
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            Self::age_bytecode_and_gc(this, aged_before_background_merge, original_objects, i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                DeserializeTest::isolate(this as *mut DeserializeTest),
                make_unique_0_cached_data(
                    (*cached_data.arrow()).data,
                    (*cached_data.arrow()).length,
                    BufferPolicy::BufferNotOwned
                )
            ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
        ConsumeCodeCacheTask::source_text_available(
            task.arrow(),
            DeserializeTest::isolate(this as *mut DeserializeTest),
            DeserializeTest::new_string(this as *mut DeserializeTest, SOURCE_CODE.p() as *const i8),
            &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
        );
        // If the top-level SFI was retained and not flushed, then no merge is
        // necessary because the results from the deserialization will be discarded.
        // If nothing at all was retained, then no merge is necessary because the
        // original Script is no longer in the compilation cache. Otherwise, a merge
        // is necessary.
        let merge_expected = !matches!(retained_before_background_merge, ScriptObjectFlag::None)
            && ((retained_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32) == 0
                || (aged_before_background_merge as i32 & ScriptObjectFlag::ToplevelSfiFlag as i32) != 0);
        check_eq_4!(
            merge_expected,
            ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
            c"merge_expected == task->ShouldMergeWithExistingScript()"
        );
        if merge_expected {
            rt::object!(merge_thread = MergeThread::construct(task.get()));
            check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
            Thread::join(merge_thread as *mut Thread);
        }
        if run_code_after_background_merge {
            let script = PersistentBase::<Script>::get(
                &raw const original_script.base,
                DeserializeTest::isolate(this as *mut DeserializeTest),
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(this as *mut DeserializeTest)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
                &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"lazy".as_ptr()),
                &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
            );
            rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
            // lazy_should_be_compiled
            Self::validate_standalone_graph_and_populate_array(
                this,
                Self::get_shared_function_info::<Script, JSFunction>(script),
                original_objects.deref(),
                i_isolate,
                true,
                true,
            );
        }
        Self::retain_objects(
            this,
            retained_after_background_merge,
            original_objects.deref(),
            retained_original_objects.deref(),
            i_isolate,
        );
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            Self::age_bytecode_and_gc(this, aged_after_background_merge, original_objects, i_isolate);
        }
        rt::scoped!(Global<Script>, new_script = Global::<Script>::new());
        {
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(this as *mut DeserializeTest, SOURCE_CODE.p() as *const i8),
                    &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(this as *mut DeserializeTest),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            PersistentBase::<Script>::reset_with_isolate(
                &raw mut new_script.base,
                DeserializeTest::isolate(this as *mut DeserializeTest),
                &raw const script,
            );
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            Self::validate_standalone_graph_and_populate_array(
                this,
                Self::get_shared_function_info::<Script, JSFunction>(script),
                new_objects.deref(),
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
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
        }
        // All tracked objects from the original Script should have been reused if
        // they're still alive.
        for index in 0..ScriptObject::ScriptObjectsCount as i32 {
            if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                original_objects.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                index as u32,
            )
            .base
            .is_weak_weak()
                && <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    new_objects.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    index as u32,
                )
                .base
                .is_weak_weak()
            {
                let _cmp = logging::cmp_eq_impl_maybe_object(
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        original_objects.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    ),
                    <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        new_objects.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        index as u32,
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"original_objects->get(index) == new_objects->get(index)");
            }
        }
        check!(
            !Script::run(
                Local::<Script>::arrow(&PersistentBase::<Script>::get(
                    &raw const new_script.base,
                    DeserializeTest::isolate(this as *mut DeserializeTest)
                )),
                DeserializeTest::context(this as *mut DeserializeTest)
            )
            .is_empty(),
            c"!new_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        let _cmp = cmp_eq_impl_local_2::<Value, Integer>(
            &DeserializeTest::run_global_func(this as *mut DeserializeTest, c"lazy".as_ptr()),
            &Integer::make(DeserializeTest::isolate(this as *mut DeserializeTest), 42),
        );
        rt::check!(_cmp, v8_fatal, c"RunGlobalFunc(\"lazy\") == v8::Integer::New(isolate(), 42)");
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_VTABLE: rt::Const<(rt::VTable<MergeDeserializedCodeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MergeDeserializedCodeTestVtable {
            destroy: MergeDeserializedCodeTest::destroy,
            delete: |p0| unsafe {
                MergeDeserializedCodeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait OpenDirectHandle<T, U>: Sized {
    unsafe fn open_direct_handle(that: *const T) -> DirectHandle<U>;
}

rt::forward!(MergeThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);
#[cfg(feature = "unittests")]
rt::forward!(MergeThread as ConstructWithTask: construct(this: *mut Self, task: *mut ConsumeCodeCacheTask) = Self::construct);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Retain everything; age nothing.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_already_compiled_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoMergeWhenAlreadyCompiled".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 877)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 877), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 877), UniquePtrMergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest>, UniquePtrMergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest>(TestFactoryImpl::<MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest>::new_merge_deserialized_code_test_no_merge_when_already_compiled_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ALREADY_COMPILED_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTestVtable {
        destroy: MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestNoMergeWhenAlreadyCompiledTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Retain nothing.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::None,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_original_was_discarded_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NoMergeWhenOriginalWasDiscarded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                886,
            ))
            .0,
            get_type_id_merge_deserialized_code_test(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                886,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                886,
            ),
            UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest>,
                        UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
                    >(TestFactoryImpl::<
                        MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
                    >::new_merge_deserialized_code_test_no_merge_when_original_was_discarded_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTestVtable {
        destroy: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The original top-level SFI is retained by the background merge task even
        // though other retainers are discarded.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_before_background_merge */ ScriptObjectFlag::None,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_no_merge_when_original_was_discarded_late_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoMergeWhenOriginalWasDiscardedLate".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 895)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 895), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 895), UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest>, UniquePtrMergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest>(TestFactoryImpl::<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest>::new_merge_deserialized_code_test_no_merge_when_original_was_discarded_late_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_NO_MERGE_WHEN_ORIGINAL_WAS_DISCARDED_LATE_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTestVtable {
        destroy: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestNoMergeWhenOriginalWasDiscardedLateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Retain all SFIs but age them.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::AllSfis,
            /* aged_before_background_merge */ ScriptObjectFlag::AllCompiledSfis,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::AllSfis,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_into_flushed_sfis_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeIntoFlushedSFIs".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 905)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 905), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 905), UniquePtrMergeDeserializedCodeTestMergeIntoFlushedSFIsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMergeIntoFlushedSFIsTest>, UniquePtrMergeDeserializedCodeTestMergeIntoFlushedSFIsTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeIntoFlushedSFIsTest>::new_merge_deserialized_code_test_merge_into_flushed_sfis_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeIntoFlushedSFIsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMergeIntoFlushedSFIsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_INTO_FLUSHED_SFIS_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeIntoFlushedSFIsTestVtable {
        destroy: MergeDeserializedCodeTestMergeIntoFlushedSFIsTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeIntoFlushedSFIsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeIntoFlushedSFIsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // This is a common scenario which requires a merge.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeBasic".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 914)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 914), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 914), UniquePtrMergeDeserializedCodeTestMergeBasicTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMergeBasicTest>, UniquePtrMergeDeserializedCodeTestMergeBasicTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeBasicTest>::new_merge_deserialized_code_test_merge_basic_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicTestVtable {
        destroy: MergeDeserializedCodeTestMergeBasicTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Retain the eager and lazy functions; discard the top-level SFI.
        // Also flush the eager function, which discards the IIFE.
        // This is a common scenario which requires a merge.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            ScriptObjectFlag::None,
            false,
            true,
        ); // aged_after_background_merge
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_with_flushing_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MergeBasicWithFlushing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                924,
            ))
            .0,
            get_type_id_merge_deserialized_code_test(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                924,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                924,
            ),
            UniquePtrMergeDeserializedCodeTestMergeBasicWithFlushingTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MergeDeserializedCodeTestMergeBasicWithFlushingTest>,
                    UniquePtrMergeDeserializedCodeTestMergeBasicWithFlushingTest,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTestMergeBasicWithFlushingTest,
                >::new_merge_deserialized_code_test_merge_basic_with_flushing_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithFlushingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithFlushingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_FLUSHING_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicWithFlushingTestVtable {
        destroy: MergeDeserializedCodeTestMergeBasicWithFlushingTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeBasicWithFlushingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeBasicWithFlushingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Flush the eager function after the background merge has taken place. In
        // this case, the data from the background thread points to the eager SFI but
        // not its bytecode, so the end result is that the eager SFI is not compiled
        // after completion on the main thread.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::EagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ false,
            /* retained_after_background_merge */ ScriptObjectFlag::None,
            /* aged_after_background_merge */ ScriptObjectFlag::EagerSfiFlag,
            /* lazy_should_be_compiled */ false,
            false,
        ); // eager_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_basic_with_late_flushing_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeBasicWithLateFlushing".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 935)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 935), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 935), UniquePtrMergeDeserializedCodeTestMergeBasicWithLateFlushingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMergeBasicWithLateFlushingTest>, UniquePtrMergeDeserializedCodeTestMergeBasicWithLateFlushingTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeBasicWithLateFlushingTest>::new_merge_deserialized_code_test_merge_basic_with_late_flushing_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeBasicWithLateFlushingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeBasicWithLateFlushingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_BASIC_WITH_LATE_FLUSHING_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeBasicWithLateFlushingTestVtable {
        destroy: MergeDeserializedCodeTestMergeBasicWithLateFlushingTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeBasicWithLateFlushingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeBasicWithLateFlushingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    pub unsafe fn test_body(this: *mut Self) {
        // The original script is run after the background merge, causing the
        // top-level SFI and lazy SFI to become compiled. However, no SFIs are
        // created when running the script, so the main thread needn't redo the merge.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelEagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_after_background_merge */ ScriptObjectFlag::None,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_run_script_but_no_re_merge_necessary_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RunScriptButNoReMergeNecessary".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 949)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 949), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 949), UniquePtrMergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest>, UniquePtrMergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest>(TestFactoryImpl::<MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest>::new_merge_deserialized_code_test_run_script_but_no_re_merge_necessary_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_RUN_SCRIPT_BUT_NO_RE_MERGE_NECESSARY_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTestVtable {
        destroy: MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestRunScriptButNoReMergeNecessaryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMainThreadReMergeTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMainThreadReMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // By flushing the eager SFI early, we cause the IIFE SFI to disappear
        // entirely. When the original script runs after the background merge, the
        // IIFE SFI is recreated. Thus, the main thread must redo the merge.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelEagerAndLazy,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::AllScriptObjects,
            /* aged_after_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_main_thread_re_merge_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MainThreadReMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 961)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 961), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 961), UniquePtrMergeDeserializedCodeTestMainThreadReMergeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMainThreadReMergeTest>, UniquePtrMergeDeserializedCodeTestMainThreadReMergeTest>(TestFactoryImpl::<MergeDeserializedCodeTestMainThreadReMergeTest>::new_merge_deserialized_code_test_main_thread_re_merge_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMainThreadReMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMainThreadReMergeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestMainThreadReMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MAIN_THREAD_RE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMainThreadReMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMainThreadReMergeTestVtable {
        destroy: MergeDeserializedCodeTestMainThreadReMergeTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMainThreadReMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMainThreadReMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRegress1360024Test {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRegress1360024Test {
    pub unsafe fn test_body(this: *mut Self) {
        // This test case triggers a re-merge on the main thread, similar to
        // MainThreadReMerge. However, it does not retain the lazy function's SFI at
        // any step, which causes the merge to use the SFI from the newly deserialized
        // script for that function. This exercises a bug in the original
        // implementation where the re-merging on the main thread would crash if the
        // merge algorithm had selected any uncompiled SFIs from the new script.
        MergeDeserializedCodeTest::test_off_thread_merge(
            this as *mut MergeDeserializedCodeTest,
            /* retained_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* aged_before_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* run_code_after_background_merge */ true,
            /* retained_after_background_merge */ ScriptObjectFlag::ToplevelAndEager,
            /* aged_after_background_merge */ ScriptObjectFlag::ToplevelSfiFlag,
            true,
            true,
        ); // lazy_should_be_compiled
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_regress1360024_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regress1360024".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 973)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 973), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 973), UniquePtrMergeDeserializedCodeTestRegress1360024Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestRegress1360024Test>, UniquePtrMergeDeserializedCodeTestRegress1360024Test>(TestFactoryImpl::<MergeDeserializedCodeTestRegress1360024Test>::new_merge_deserialized_code_test_regress1360024_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestRegress1360024Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestRegress1360024TestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test),
    pub setup: unsafe fn(*mut MergeDeserializedCodeTestRegress1360024Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_REGRESS1360024_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestRegress1360024TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestRegress1360024TestVtable {
        destroy: MergeDeserializedCodeTestRegress1360024Test::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestRegress1360024Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestRegress1360024Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, rt::EMPTY.as_ptr()))
            )
        );
        rt::scoped!(Global<Script>, original_script = Global::<Script>::new());
        // Compile the script for the first time, to both populate the Isolate
        // compilation cache and produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE_CODE.p() as *const i8),
                &raw mut origin,
            ));
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
            // Retain the v8::Script (a JSFunction) so we can run it later.
            PersistentBase::<Script>::reset_with_isolate(
                &raw mut original_script.base,
                DeserializeTest::isolate(&raw mut (*this).base.base),
                &raw const script,
            );
        }
        // Age the top-level bytecode so that the Isolate compilation cache will
        // contain only the Script.
        SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
            Script,
            JSFunction,
        >(PersistentBase::<Script>::get(
            &raw const original_script.base,
            DeserializeTest::isolate(&raw mut (*this).base.base),
        )));
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_0_cached_data(
                    (*cached_data.arrow()).data,
                    (*cached_data.arrow()).length,
                    BufferPolicy::BufferNotOwned
                )
            ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
        // At this point, the cached script's top-level SFI is not compiled, so a
        // background merge is recommended.
        ConsumeCodeCacheTask::source_text_available(
            task.arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE_CODE.p() as *const i8),
            &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
        );
        check!(
            ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
            c"task->ShouldMergeWithExistingScript()"
        );
        // Run the original script, which will cause its top-level SFI to become
        // compiled again, and make the SFI for the nested function exist.
        check!(
            !Script::run(
                Local::<Script>::arrow(&PersistentBase::<Script>::get(
                    &raw const original_script.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base)
                )),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .is_empty(),
            c"!original_script.Get(isolate())->Run(context()).IsEmpty()"
        );
        // The background merge does nothing and requests no follow-up work on the
        // main thread because the original script has the same SFIs at the same level
        // of compiledness.
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
        Thread::join(merge_thread as *mut Thread);
        // Complete compilation on the main thread. Even though no follow-up work is
        // required, this step should reuse the original script.
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE_CODE.p() as *const i8),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ));
        let _cmp = cmp_eq_impl_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
            MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(script),
            MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(PersistentBase::<Script>::get(
                &raw const original_script.base,
                DeserializeTest::isolate(&raw mut (*this).base.base),
            )),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"GetSharedFunctionInfo(script) == GetSharedFunctionInfo(original_script.Get(isolate()))"
        );
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_with_no_follow_up_work_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MergeWithNoFollowUpWork".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                988,
            ))
            .0,
            get_type_id_merge_deserialized_code_test(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                988,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                988,
            ),
            UniquePtrMergeDeserializedCodeTestMergeWithNoFollowUpWorkTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest>,
                    UniquePtrMergeDeserializedCodeTestMergeWithNoFollowUpWorkTest,
                >(TestFactoryImpl::<
                    MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest,
                >::new_merge_deserialized_code_test_merge_with_no_follow_up_work_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_SOURCE_CODE: rt::Const<[i8; 16]> = rt::Const::new(rt::chars(b"function f() {}"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest),
    pub setup:
        unsafe fn(*mut MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_WITH_NO_FOLLOW_UP_WORK_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeWithNoFollowUpWorkTestVtable {
        destroy: MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeWithNoFollowUpWorkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, rt::EMPTY.as_ptr()))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE.p()
                        as *const i8,
                ),
                &raw mut origin,
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Cause the function to become compiled before creating the code cache.
            let expected = MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                FUNCTION_TEXT.p() as *const u8,
                NewStringType::Normal,
                -1,
            ));
            let actual = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"f".as_ptr());
            check!(
                Value::strict_equals(Local::<String>::arrow(&raw const expected) as *const Value, actual),
                c"expected->StrictEquals(actual)"
            );
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        CompilationCache::clear(isolate::Isolate::compilation_cache(i_isolate));
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE.p()
                        as *const i8,
                ),
                &raw mut origin,
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                Script,
                JSFunction,
            >(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_0_cached_data(
                    (*cached_data.arrow()).data,
                    (*cached_data.arrow()).length,
                    BufferPolicy::BufferNotOwned
                )
            ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
        // At this point, the cached script's function 'f' is not compiled, but the
        // matching function in the deserialized graph is compiled, so a background
        // merge is recommended.
        ConsumeCodeCacheTask::source_text_available(
            task.arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::new_string(
                &raw mut (*this).base.base,
                MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE.p()
                    as *const i8,
            ),
            &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
        );
        check!(
            ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
            c"task->ShouldMergeWithExistingScript()"
        );
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
        Thread::join(merge_thread as *mut Thread);
        // Complete compilation on the main thread. This step installs compiled data
        // for the function 'f'.
        rt::scoped!(
            ScriptCompilerSource,
            source = ScriptCompilerSource::with_origin(
                DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE.p()
                        as *const i8
                ),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data),
                unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)
            )
        );
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            !Script::run(
                Local::<Script>::arrow(&raw const script),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .is_empty(),
            c"!script->Run(context()).IsEmpty()"
        );
        // Ensure that we can get the string representation of 'f', which requires the
        // ScopeInfo to be set correctly.
        let expected = MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
            DeserializeTest::isolate(&raw mut (*this).base.base),
            FUNCTION_TEXT.p() as *const u8,
            NewStringType::Normal,
            -1,
        ));
        let actual = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"f".as_ptr());
        check!(
            Value::strict_equals(Local::<String>::arrow(&raw const expected) as *const Value, actual),
            c"expected->StrictEquals(actual)"
        );
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_compiles_lazy_function_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeThatCompilesLazyFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1072)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1072), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1072), UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest>, UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest>::new_merge_deserialized_code_test_merge_that_compiles_lazy_function_test())).0) as *mut TestFactoryBase)
    };
}

pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_TEST_BODY_SOURCE_CODE: rt::Const<
    [i8; 65],
> = rt::Const::new(rt::chars(b"var f = function () {var s = f.toString(); f = null; return s;};"));

pub static FUNCTION_TEXT: rt::Const<[u8; 56]> = rt::Const::new(rt::filled(
    [
        102u8, 117, 110, 99, 116, 105, 111, 110, 32, 40, 41, 32, 123, 118, 97, 114, 32, 115, 32, 61, 32, 102, 46, 116,
        111, 83, 116, 114, 105, 110, 103, 40, 41, 59, 32, 102, 32, 61, 32, 110, 117, 108, 108, 59, 32, 114, 101, 116,
        117, 114, 110, 32, 115, 59, 125,
    ],
    0u8,
));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTestVtable {
        destroy: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).verify_code_merge, true);
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, rt::EMPTY.as_ptr()))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::new_string(&raw mut (*this).base.base, MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p() as *const i8), &raw mut origin));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Cause the inner function to become compiled before creating the code
            // cache.
            let actual = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"f".as_ptr());
            check_eq!(
                42,
                Maybe::<i32>::from_just_move(&mut Value::int32_value(
                    Local::<Value>::arrow(&raw const actual),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )),
                c"42 == actual->Int32Value(context()).FromJust()"
            );
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
        }
        CompilationCache::clear(isolate::Isolate::compilation_cache(i_isolate));
        // Compile the script for the second time, but don't run the function 'f'.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::new_string(&raw mut (*this).base.base, MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p() as *const i8), &raw mut origin));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                Script,
                JSFunction,
            >(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_0_cached_data(
                    (*cached_data.arrow()).data,
                    (*cached_data.arrow()).length,
                    BufferPolicy::BufferNotOwned
                )
            ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
        ConsumeCodeCacheTask::source_text_available(task.arrow(), DeserializeTest::isolate(&raw mut (*this).base.base), DeserializeTest::new_string(&raw mut (*this).base.base, MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p() as *const i8), &PersistentScriptOrigin::as_script_origin(&raw const default_origin));
        check!(
            ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
            c"task->ShouldMergeWithExistingScript()"
        );
        // Request block at sync point before background thread reads outer scope
        // info.
        SynchronizationPointSupport::request_block_at(
            SynchronizationPointSupport::get(),
            &mut rt::scoped(string::with_s(c"BeforeGetOuterScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            TimeDelta::from_seconds(10),
        );
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
        // Wait until background merge is paused at the sync point.
        check!(SynchronizationPointSupport::wait_until_blocked(SynchronizationPointSupport::get(), string_view::of(c"BeforeGetOuterScopeInfo"), TimeDelta::from_seconds(10)), c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"BeforeGetOuterScopeInfo\", base::TimeDelta::FromSeconds(10))");
        // While background merge is paused before reading outer scope info, trigger
        // real lazy compilation of 'f' on the main thread.
        let actual = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"f".as_ptr());
        check_eq!(
            42,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const actual),
                DeserializeTest::context(&raw mut (*this).base.base)
            )),
            c"42 == actual->Int32Value(context()).FromJust()"
        );
        // Resume the background merge thread.
        check!(
            SynchronizationPointSupport::resume(
                SynchronizationPointSupport::get(),
                string_view::of(c"BeforeGetOuterScopeInfo")
            ),
            c"base::SynchronizationPointSupport::Get()->Resume( \"BeforeGetOuterScopeInfo\")"
        );
        Thread::join(merge_thread as *mut Thread);
        // Complete compilation on the main thread.
        rt::scoped!(ScriptCompilerSource, source = ScriptCompilerSource::with_origin(DeserializeTest::new_string(&raw mut (*this).base.base, MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE.p() as *const i8), &PersistentScriptOrigin::as_script_origin(&raw const default_origin), unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut cached_data), unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)));
        let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            DeserializeTest::context(&raw mut (*this).base.base),
            &raw mut source,
            ScriptCompiler::CONSUME_CODE_CACHE,
            NoCacheReason::NoCacheNoReason,
        ));
        check!(
            !Script::run(
                Local::<Script>::arrow(&raw const script),
                DeserializeTest::context(&raw mut (*this).base.base)
            )
            .is_empty(),
            c"!script->Run(context()).IsEmpty()"
        );
        let actual = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"f".as_ptr());
        check_eq!(
            42,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const actual),
                DeserializeTest::context(&raw mut (*this).base.base)
            )),
            c"42 == actual->Int32Value(context()).FromJust()"
        );
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_compiles_lazy_function_with_outer_scope_info_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeThatCompilesLazyFunctionWithOuterScopeInfo".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1173)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1173), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1173), UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest>, UniquePtrMergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest>(TestFactoryImpl::<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest>::new_merge_deserialized_code_test_merge_that_compiles_lazy_function_with_outer_scope_info_test())).0) as *mut TestFactoryBase)
    };
}

pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_TEST_BODY_SOURCE_CODE: rt::Const<[i8; 146]> = rt::Const::new(rt::chars(b"var outer = function () {\n  var x = 1;\n  var g = function () { return x; };\n  var f = function () { return 42; };\n  return f;\n};\nvar f = outer();"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_COMPILES_LAZY_FUNCTION_WITH_OUTER_SCOPE_INFO_TEST_VTABLE: rt::Const<
    (rt::VTable<MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTestVtable {
        destroy: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeThatCompilesLazyFunctionWithOuterScopeInfoTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// POC: Relaxed-store publication of fresh SharedFunctionInfo into
/// Script::infos() read concurrently by BackgroundMergeTask without acquire.
///
/// Writer (main thread): calling an uncompiled outer closure triggers lazy
/// compilation, which for every nested function literal calls
/// Compiler::get_shared_function_info -> new_shared_function_info_for_literal ->
/// SharedFunctionInfo::set_script. set_script publishes the freshly-allocated
/// SFI into the live cached Script's infos() WeakFixedArray with a relaxed
/// store (fixed-array-inl.h TaggedArrayBase::set -> relaxed_store).
///
/// Reader (background thread): BackgroundMergeTask::begin_merge_in_background
/// iterates the same infos() array and relaxed-loads each slot
/// (compiler.cc:2447), then immediately dereferences the loaded object
/// (has_bytecode_array / scope_info / record_scope_infos at 2466-2504).
///
/// There is no release fence between SFI field initialisation and the infos()
/// pointer store, and no acquire on the infos() load. TSAN reports this as a
/// data race; on ARM/ARM64 the background thread may observe the new pointer
/// before the SFI's field stores are visible.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_compile_dispatcher, false);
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
        let num_pad: i32 = 60;
        let pad_inner: i32 = 400;
        let num_quick: i32 = 200;
        rt::scoped!(string, src = string::with_s(c"var pad = [];\n".as_ptr(), rt::zeroed!(allocator<i8>)));
        for o in 0..num_pad {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_str_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"pad[".as_ptr(), {
                            to_string(t.p(), o);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"] = function(){\n".as_ptr(),
                );
                string::add_assign(&raw mut src, t_3.live());
            }
            for j in 0..pad_inner {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    add_str_string(
                        t_4.p(),
                        {
                            add(
                                t_5.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add_str(t_2.p(), c"  var g".as_ptr(), {
                                                to_string(t.p(), j);
                                                t.live()
                                            });
                                            t_2.live()
                                        },
                                        c" = function(){return ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                {
                                    to_string(t_6.p(), j);
                                    t_6.live()
                                },
                            );
                            t_5.live()
                        },
                        c";};\n".as_ptr(),
                    );
                    string::add_assign(&raw mut src, t_4.live());
                }
            }
            string::add_assign_2(&raw mut src, c"};\n".as_ptr());
        }
        string::add_assign_2(&raw mut src, c"var quick = [];\n".as_ptr());
        for q in 0..num_quick {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                add_str_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"quick[".as_ptr(), {
                            to_string(t.p(), q);
                            t.live()
                        });
                        t_2.live()
                    },
                    c"] = function(){ let c=1; var i=function(){return c;}; };\n".as_ptr(),
                );
                string::add_assign(&raw mut src, t_3.live());
            }
        }
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, rt::EMPTY.as_ptr()))
            )
        );
        // 1) Compile, run the toplevel (creates JSFunctions for outers), call every
        // outer so that *all* nested SFIs exist and get serialised into the code
        // cache. A fully-populated cache makes the background merge do non-trivial
        // work for every slot, lengthening the race window.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, string::c_str(&raw const src)),
                &raw mut origin,
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Compile all padding + quick closures so the code cache is fully
            // populated; this makes the deserialised new_script have an SFI in every
            // slot, so the background merge does work for every iteration.
            check!(!Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(DeserializeTest::context(&raw mut (*this).base.base), DeserializeTest::new_string(&raw mut (*this).base.base, c"for (var p of pad) p(); for (var q of quick) q();".as_ptr()), std::ptr::null_mut::<ScriptOrigin>()))), DeserializeTest::context(&raw mut (*this).base.base)).is_empty(), c"!Script::Compile( context(), NewString(\"for (var p of pad) p(); for (var q of quick) q();\")) .ToLocalChecked() ->Run(context()) .IsEmpty()");
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                    &raw const script,
                ))),
            );
            // Age every compiled SFI in the live cached Script's infos()
            let i_script = cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                SharedFunctionInfo::script(
                    MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(script).arrow(),
                ),
            );
            let old_infos = Handle::<WeakFixedArray>::with_object(script::Script::infos(i_script.arrow()), i_isolate);
            // Age every compiled SFI so its bytecode is flushed on the next GC. This
            // drops the only strong references to the nested SFIs (the outer constant
            // pools), so after GC the nested infos() slots become cleared and
            // subsequent lazy compilation will allocate *fresh* SFIs there.
            let mut k: u32 = 0;
            while k < *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                old_infos.arrow().arrow() as *const FixedArrayBase
            )) {
                let mo = <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    old_infos.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    k,
                );
                let mut ho = TaggedHeapObject::new();
                if mo.base.get_heap_object_if_weak_weak(&raw mut ho)
                    && is::<
                        TaggedHeapObject,
                        CastTraitsImpl<SharedFunctionInfo>,
                        HeapObject,
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        CastTraitsSharedFunctionInfo,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(ho)
                {
                    let sfi = cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(ho);
                    if SharedFunctionInfo::is_compiled(sfi.arrow()) {
                        SharedFunctionInfo::ensure_old_for_testing(sfi);
                    }
                }
                k += 1;
            }
        }
        {
            rt::object!(
                no_css =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Pre-fetch the surviving quick JSFunctions so the lazy-compile loop below
        // has minimal overhead between merge_thread.start() and the first set_script.
        rt::scoped!(VectorFunction, quick_funcs = VectorFunction::with_n(num_quick as usize));
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let arr = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&DeserializeTest::context(
                    &raw mut (*this).base.base,
                )))),
                DeserializeTest::context(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, c"quick".as_ptr())),
            ))
            .as_();
            for q in 0..num_quick {
                let f = MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Object>::arrow(&raw const arr),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    q as u32,
                ));
                check!(Value::is_function(Local::<Value>::arrow(&raw const f)), c"f->IsFunction()");
                PersistentBase::<Function>::reset_with_isolate(
                    VectorFunction::index_mut(&raw mut quick_funcs, q as usize) as *mut PersistentBase<Function>,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &f.as_function(),
                );
            }
        }
        // 2) Deserialise the (fully-populated) cache off-thread.
        rt::object!(
            deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                make_unique_0_cached_data(
                    (*cached_data.arrow()).data,
                    (*cached_data.arrow()).length,
                    BufferPolicy::BufferNotOwned
                )
            ))
        );
        check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
        Thread::join(deserialize_thread as *mut Thread);
        rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
        ConsumeCodeCacheTask::source_text_available(
            task.arrow(),
            DeserializeTest::isolate(&raw mut (*this).base.base),
            DeserializeTest::new_string(&raw mut (*this).base.base, string::c_str(&raw const src)),
            &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
        );
        check!(
            ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
            c"task->ShouldMergeWithExistingScript()"
        );
        // 3) RACE: start the background merge, then on the main thread immediately
        // lazy-compile the small `quick` closures.
        //
        // Background: begin_merge_in_background iterates all ~24k infos() slots,
        // relaxed-loading each one (compiler.cc:2447) and dereferencing every weak
        // entry (has_bytecode_array / scope_info / set_scope_info / record_scope_infos at
        // compiler.cc:2466-2504) without any acquire fence or lock.
        //
        // Main thread: each quick[q]() call lazy-compiles the closure body,
        // creating a fresh nested SharedFunctionInfo (published into the live
        // Script's infos() via set_script -> WeakFixedArray::set -> relaxed_store)
        // and installing a fresh ScopeInfo on the existing quick[q] SFI -- both
        // mutate state reachable from old_script->infos() while the background
        // merge is reading and writing the same fields with plain non-atomic
        // accessors (e.g. TaggedField::load at tagged-field-inl.h:234).
        rt::object!(merge_thread = MergeThread::construct(task.get()));
        check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            for q in 0..num_quick {
                MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                    Local::<Function>::arrow(&PersistentBase::<Function>::get(
                        VectorFunction::index_mut(&raw mut quick_funcs, q as usize) as *const PersistentBase<Function>,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    )),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    Local::<Value>::from_local_primitive(undefined(DeserializeTest::isolate(
                        &raw mut (*this).base.base,
                    ))),
                    0,
                    std::ptr::null_mut::<Local<Value>>(),
                ));
            }
        }
        Thread::join(merge_thread as *mut Thread);
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_disabled_concurrent_lazy_compile_during_background_merge_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DISABLED_ConcurrentLazyCompileDuringBackgroundMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1306)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1306), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1306), UniquePtrMergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest>, UniquePtrMergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest>(TestFactoryImpl::<MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest>::new_merge_deserialized_code_test_disabled_concurrent_lazy_compile_during_background_merge_test())).0) as *mut TestFactoryBase)
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_VTABLE
        );
        // POC: Relaxed-store publication of fresh SharedFunctionInfo into
        // Script::infos() read concurrently by BackgroundMergeTask without acquire.
        //
        // Writer (main thread): calling an uncompiled outer closure triggers lazy
        // compilation, which for every nested function literal calls
        // Compiler::get_shared_function_info -> new_shared_function_info_for_literal ->
        // SharedFunctionInfo::set_script. set_script publishes the freshly-allocated
        // SFI into the live cached Script's infos() WeakFixedArray with a relaxed
        // store (fixed-array-inl.h TaggedArrayBase::set -> relaxed_store).
        //
        // Reader (background thread): BackgroundMergeTask::begin_merge_in_background
        // iterates the same infos() array and relaxed-loads each slot
        // (compiler.cc:2447), then immediately dereferences the loaded object
        // (has_bytecode_array / scope_info / record_scope_infos at 2466-2504).
        //
        // There is no release fence between SFI field initialisation and the infos()
        // pointer store, and no acquire on the infos() load. TSAN reports this as a
        // data race; on ARM/ARM64 the background thread may observe the new pointer
        // before the SFI's field stores are visible.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_DISABLED_CONCURRENT_LAZY_COMPILE_DURING_BACKGROUND_MERGE_TEST_VTABLE:
    rt::Const<(rt::VTable<MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTestVtable {
            destroy: MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest::destroy,
            delete: |p0| unsafe {
                MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MergeDeserializedCodeTestDISABLEDConcurrentLazyCompileDuringBackgroundMergeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        let simultaneous_scripts: i32 = 10;
        rt::scoped!(VectorCachedData, cached_data = VectorCachedData::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, rt::EMPTY.as_ptr()))
            )
        );
        // Compile the script for the first time to produce code cache data.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, SOURCE_CODE.p() as *const i8),
                &raw mut origin,
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            // Create a bunch of copies of the code cache data.
            for _ in 0..simultaneous_scripts {
                VectorCachedData::emplace_back_14::<CachedData, default_delete<CachedData>, (), ()>(
                    &raw mut cached_data,
                    &mut ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                        &raw const script,
                    ))),
                );
            }
            // Age the top-level bytecode so that the Isolate compilation cache will
            // contain only the Script.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                Script,
                JSFunction,
            >(script));
        }
        {
            // We need to invoke GC without stack, otherwise some objects may survive.
            rt::object!(
                no_stack_scanning =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            // A second round of GC is necessary in case incremental marking had already
            // started before the bytecode was aged.
            invoke_major_gc(i_isolate);
        }
        // Start several background deserializations.
        rt::scoped!(VectorDeserializeThread, deserialize_threads = VectorDeserializeThread::new());
        for i in 0..simultaneous_scripts {
            VectorDeserializeThread::push_back(
                &raw mut deserialize_threads,
                &mut rt::scoped(make_unique_consume_code_cache_task::<DeserializeThread>(
                    ScriptCompiler::start_consuming_code_cache(
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                        make_unique_0_cached_data(
                            (*(*VectorCachedData::index_mut(&raw mut cached_data, i as usize)).arrow()).data,
                            (*(*VectorCachedData::index_mut(&raw mut cached_data, i as usize)).arrow()).length,
                            BufferPolicy::BufferNotOwned,
                        ),
                    ),
                ))
                .0,
            );
        }
        for i in 0..simultaneous_scripts {
            check!(
                Thread::start((*VectorDeserializeThread::index_mut(&raw mut deserialize_threads, i as usize)).arrow()
                    as *mut Thread),
                c"deserialize_threads[i]->Start()"
            );
        }
        for i in 0..simultaneous_scripts {
            Thread::join(
                (*VectorDeserializeThread::index_mut(&raw mut deserialize_threads, i as usize)).arrow() as *mut Thread
            );
        }
        // Start background merges for all of those simultaneous scripts.
        rt::scoped!(VectorConsumeCodeCacheTask, tasks = VectorConsumeCodeCacheTask::new());
        rt::scoped!(VectorMergeThread, merge_threads = VectorMergeThread::new());
        for i in 0..simultaneous_scripts {
            VectorConsumeCodeCacheTask::push_back(
                &raw mut tasks,
                &mut rt::scoped(DeserializeThread::take_task(
                    (*VectorDeserializeThread::index_mut(&raw mut deserialize_threads, i as usize)).arrow(),
                ))
                .0,
            );
            ConsumeCodeCacheTask::source_text_available(
                (*VectorConsumeCodeCacheTask::index_mut(&raw mut tasks, i as usize)).arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, SOURCE_CODE.p() as *const i8),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
            );
            check!(
                ConsumeCodeCacheTask::should_merge_with_existing_script(
                    (*VectorConsumeCodeCacheTask::index_mut(&raw mut tasks, i as usize)).arrow()
                ),
                c"tasks[i]->ShouldMergeWithExistingScript()"
            );
            VectorMergeThread::push_back(
                &raw mut merge_threads,
                &mut rt::scoped(make_unique_consume_code_cache_task::<MergeThread>(
                    (*VectorConsumeCodeCacheTask::index_mut(&raw mut tasks, i as usize)).get(),
                ))
                .0,
            );
        }
        for i in 0..simultaneous_scripts {
            check!(
                Thread::start(
                    (*VectorMergeThread::index_mut(&raw mut merge_threads, i as usize)).arrow() as *mut Thread
                ),
                c"merge_threads[i]->Start()"
            );
        }
        for i in 0..simultaneous_scripts {
            Thread::join((*VectorMergeThread::index_mut(&raw mut merge_threads, i as usize)).arrow() as *mut Thread);
        }
        // Complete compilation of each script on the main thread. The first one will
        // actually finish its merge; the others will abandon their in-progress merges
        // and instead use the result from the first script since it will be in the
        // Isolate compilation cache.
        let mut first_script_sfi = Handle::<SharedFunctionInfo>::new();
        for i in 0..simultaneous_scripts {
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(&raw mut (*this).base.base, SOURCE_CODE.p() as *const i8),
                    &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(VectorCachedData::index_mut(
                        &raw mut cached_data,
                        i as usize
                    )),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(
                        VectorConsumeCodeCacheTask::index_mut(&raw mut tasks, i as usize)
                    )
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            if i == 0 {
                first_script_sfi = handle::<Tagged<SharedFunctionInfo>, SharedFunctionInfo>(
                    MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(script),
                    i_isolate,
                );
            } else {
                let _cmp = cmp_eq_impl_tagged::<SharedFunctionInfo, SharedFunctionInfo>(
                    first_script_sfi.deref(),
                    MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(script),
                );
                rt::check!(_cmp, v8_fatal, c"*first_script_sfi == GetSharedFunctionInfo(script)");
            }
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
        }
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_merge_that_starts_but_does_not_finish_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MergeThatStartsButDoesNotFinish".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1457,
            ))
            .0,
            get_type_id_merge_deserialized_code_test(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1457,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1457,
            ),
            UniquePtrMergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest>,
                        UniquePtrMergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
                    >(TestFactoryImpl::<
                        MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
                    >::new_merge_deserialized_code_test_merge_that_starts_but_does_not_finish_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MERGE_THAT_STARTS_BUT_DOES_NOT_FINISH_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTestVtable {
        destroy: MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestMergeThatStartsButDoesNotFinishTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
            true,
        );
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, cached_data = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
        let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
        rt::scoped!(
            PersistentScriptOrigin,
            default_origin = PersistentScriptOrigin::new(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                Local::<Value>::from_local(DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    c"http://example.com/test.js".as_ptr()
                ))
            )
        );
        // Setup: define `await` and `top` in global scope for classic script parse.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let setup = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    c"var await = 6; globalThis.top = globalThis;".as_ptr(),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const setup),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!setup->Run(context()).IsEmpty()"
            );
        }
        // Step 1: Compile and run as a classic script, populating the Isolate
        // compilation cache and retaining catch-block closures in globalThis.__keep.
        // Also compile as a module with the same resource name and create a module
        // code cache, then age and flush the classic script's top-level bytecode.
        {
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            let mut classic_origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                &raw mut classic_origin,
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            rt::local!(
                module_origin = ScriptOrigin::construct(
                    Local::<Value>::from_local(DeserializeTest::new_string(
                        &raw mut (*this).base.base,
                        c"http://example.com/test.js".as_ptr()
                    )),
                    0,
                    0,
                    false,
                    -1,
                    Local::<Value>::new(),
                    false,
                    false,
                    /* is_module= */ true,
                    Local::<Data>::new()
                )
            );
            rt::scoped!(
                ScriptCompilerSource,
                module_source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                    module_origin,
                    std::ptr::null_mut::<CachedData>(),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let module = MaybeLocal::<Module>::to_local_checked(&mut ScriptCompiler::compile_module(
                DeserializeTest::isolate(&raw mut (*this).base.base),
                &raw mut module_source,
                ScriptCompiler::NO_COMPILE_OPTIONS,
                NoCacheReason::NoCacheNoReason,
            ));
            unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                &raw mut cached_data,
                ScriptCompiler::create_code_cache_unbound_module_script(Module::get_unbound_module_script(Local::<
                    Module,
                >::arrow(
                    &raw const module,
                ))),
            );
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                Script,
                JSFunction,
            >(script));
        }
        // Step 2: Flush the classic script's top-level bytecode via major GC.
        {
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Step 3a: Start off-thread consumption of the MODULE code cache, then notify
        // source_text_available with the CLASSIC ScriptOrigin after Run() completes.
        {
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, task_cached_data = make_unique_0_cached_data((*cached_data.arrow()).data, (*cached_data.arrow()).length, BufferPolicy::BufferNotOwned));
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    make_unique_0_cached_data(
                        (*cached_data.arrow()).data,
                        (*cached_data.arrow()).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
            ConsumeCodeCacheTask::source_text_available(
                task.arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
            );
            check!(
                !ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
                c"!task->ShouldMergeWithExistingScript()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                    &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut task_cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(!script.base.base.is_empty(), c"!script.IsEmpty()");
            check!(
                (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"source.GetCachedData()->rejected"
            );
            // Age and flush the recompiled classic script's top-level bytecode again so
            // Step 3b also sees a flushed Script in the Isolate compilation cache.
            SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                Script,
                JSFunction,
            >(script));
        }
        {
            rt::object!(
                no_css_scope =
                    DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(i_isolate))
            );
            invoke_major_gc(i_isolate);
            invoke_major_gc(i_isolate);
        }
        // Step 3b: Also test calling source_text_available on the main thread BEFORE
        // Run() executes on the background thread.
        {
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, task_cached_data = make_unique_0_cached_data((*cached_data.arrow()).data, (*cached_data.arrow()).length, BufferPolicy::BufferNotOwned));
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::with_p(ScriptCompiler::start_consuming_code_cache(DeserializeTest::isolate(&raw mut (*this).base.base), make_unique_0_cached_data((*cached_data.arrow()).data, (*cached_data.arrow()).length, BufferPolicy::BufferNotOwned))));
            ConsumeCodeCacheTask::source_text_available(
                task.arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
            );
            rt::object!(
                deserialize_thread = DeserializeThread::construct(unique_ptr::<
                    ConsumeCodeCacheTask,
                    default_delete<ConsumeCodeCacheTask>,
                >::release(&raw mut task))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::assign_move_unique_ptr(
                &raw mut task,
                &mut rt::scoped(DeserializeThread::take_task(deserialize_thread)).0,
            );
            check!(
                !ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
                c"!task->ShouldMergeWithExistingScript()"
            );
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(&raw mut (*this).base.base, POLYGLOT_SOURCE.p() as *const i8),
                    &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut task_cached_data),
                    unique_ptr::<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>::release(&raw mut task)
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(!script.base.base.is_empty(), c"!script.IsEmpty()");
            check!(
                (*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"source.GetCachedData()->rejected"
            );
            let run_kept = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                DeserializeTest::new_string(
                    &raw mut (*this).base.base,
                    c"for (const f of globalThis.__keep) f();".as_ptr(),
                ),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const run_kept),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!run_kept->Run(context()).IsEmpty()"
            );
        }
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_module_cache_classic_script_mismatch_test_test_info() {
    *MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ModuleCacheClassicScriptMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                1551,
            ))
            .0,
            get_type_id_merge_deserialized_code_test(),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1551,
            ),
            SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(),
                1551,
            ),
            UniquePtrMergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest>,
                        UniquePtrMergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
                    >(TestFactoryImpl::<
                        MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
                    >::new_merge_deserialized_code_test_module_cache_classic_script_mismatch_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static POLYGLOT_SOURCE: rt::Const<[i8; 320]> = rt::Const::new(rt::chars(b"let L0 = 1;\nvar z, o;\nfunction g() { throw 1; }\nfunction K(a, b) { var t = globalThis.top; (t.__keep = t.__keep || []).push(a, b); }\nz = await /1; function lazyOuter() { function inner() {} } { try { g() } catch /* 1, o = { a: function () {}, 'NAMENAMENAMENAME' //*/\n(e) { K(() => e, function later() { return e }) } }\n"));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_MODULE_CACHE_CLASSIC_SCRIPT_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTestVtable {
        destroy: MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest::destroy,
        delete: |p0| unsafe {
            MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MergeDeserializedCodeTestModuleCacheClassicScriptMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Regression test for crbug.com/589815794:
/// Serializer::ObjectSerializer::VisitPointers must not coalesce ReadOnlySpace
/// slots into output_raw_data runs, because BackgroundMergeTask can concurrently
/// overwrite ScopeInfo::inferred_function_name with a mutable heap string
/// between VisitPointers and output_raw_data's put_raw, leaving a raw dangling
/// compressed heap pointer in the serialized code cache.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    pub base: MergeDeserializedCodeTest,
}

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            merge_scope = FlagScope::<bool>::construct(
                &raw mut (*V8_FLAGS.p()).merge_background_deserialized_script_with_compilation_cache,
                true
            )
        );
        rt::object!(lazy_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).lazy, true));
        rt::object!(flush_scope = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).flush_bytecode, true));
        rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, raced_cache = unique_ptr::<CachedData, default_delete<CachedData>>::new());
        {
            rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
            let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
            rt::scoped!(
                PersistentScriptOrigin,
                default_origin = PersistentScriptOrigin::new(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    Local::<Value>::from_local(DeserializeTest::new_string(
                        &raw mut (*this).base.base,
                        c"http://example.com/race.js".as_ptr()
                    ))
                )
            );
            rt::scoped!(unique_ptr<CachedData, default_delete<CachedData>>, heap_name_cache = unique_ptr::<CachedData, default_delete<CachedData>>::new());
            // 1. Flush G's eagerly-compiled bytecode and recompile G lazily so
            // Parser::do_parse_function pushes "G" as enclosing name, giving copyWithin a
            // mutable heap-allocated inferred name ("G.copyWithin") in the code cache.
            {
                let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
                let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    DeserializeTest::context(&raw mut (*this).base.base),
                    DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE.p() as *const i8),
                    &raw mut origin,
                ));
                check!(
                    !Script::run(
                        Local::<Script>::arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .is_empty(),
                    c"!script->Run(context()).IsEmpty()"
                );
                let g_val = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&DeserializeTest::context(
                        &raw mut (*this).base.base,
                    )))),
                    DeserializeTest::context(&raw mut (*this).base.base),
                    Local::<Value>::from_local(DeserializeTest::new_string(&raw mut (*this).base.base, c"G".as_ptr())),
                ));
                check!(Value::is_function(Local::<Value>::arrow(&raw const g_val)), c"g_val->IsFunction()");
                SharedFunctionInfo::ensure_old_for_testing(MergeDeserializedCodeTest::get_shared_function_info::<
                    Function,
                    JSReceiver,
                >(g_val.as_function()));
                {
                    rt::object!(
                        no_css = DisableConservativeStackScanningScopeForTesting::construct(
                            isolate::Isolate::heap_mut(i_isolate)
                        )
                    );
                    invoke_major_gc(i_isolate);
                    invoke_major_gc(i_isolate);
                }
                let inner_val = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"G".as_ptr());
                check!(Value::is_function(Local::<Value>::arrow(&raw const inner_val)), c"inner_val->IsFunction()");
                let inner_fn = inner_val.as_function();
                check!(
                    !Function::call(
                        Local::<Function>::arrow(&raw const inner_fn),
                        DeserializeTest::context(&raw mut (*this).base.base),
                        Local::<Value>::from_local_primitive(undefined(DeserializeTest::isolate(
                            &raw mut (*this).base.base
                        ))),
                        0,
                        std::ptr::null_mut::<Local<Value>>()
                    )
                    .is_empty(),
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info::<Function, JSReceiver>(inner_fn);
                check!(SharedFunctionInfo::has_scope_info(inner_sfi.arrow()), c"inner_sfi->HasScopeInfo()");
                check!(
                    ScopeInfo::has_inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow()),
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred = TaggedObject::from_tagged_impl(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow())
                        .base
                        .base,
                );
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    !HeapLayout::in_read_only_space(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, objects::Object>(inferred)
                    ),
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                    &raw mut heap_name_cache,
                    ScriptCompiler::create_code_cache(Script::get_unbound_script(Local::<Script>::arrow(
                        &raw const script,
                    ))),
                );
            }
            CompilationCache::clear(isolate::Isolate::compilation_cache(i_isolate));
            // 2. Compile the same script fresh so G is eagerly parsed without pushing
            // "G" as enclosing name, leaving copyWithin's
            // ScopeInfo::inferred_function_name as the non-root ReadOnlySpace string
            // "copyWithin".
            rt::scoped!(Global<Function>, kept_inner_fn = Global::<Function>::new());
            {
                let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
                let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    DeserializeTest::context(&raw mut (*this).base.base),
                    DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE.p() as *const i8),
                    &raw mut origin,
                ));
                check!(
                    !Script::run(
                        Local::<Script>::arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .is_empty(),
                    c"!script->Run(context()).IsEmpty()"
                );
                let inner_val = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"G".as_ptr());
                check!(Value::is_function(Local::<Value>::arrow(&raw const inner_val)), c"inner_val->IsFunction()");
                let inner_fn = inner_val.as_function();
                check!(
                    !Function::call(
                        Local::<Function>::arrow(&raw const inner_fn),
                        DeserializeTest::context(&raw mut (*this).base.base),
                        Local::<Value>::from_local_primitive(undefined(DeserializeTest::isolate(
                            &raw mut (*this).base.base
                        ))),
                        0,
                        std::ptr::null_mut::<Local<Value>>()
                    )
                    .is_empty(),
                    c"!inner_fn->Call(context(), Undefined(isolate()), 0, nullptr) .IsEmpty()"
                );
                PersistentBase::<Function>::reset_with_isolate(
                    &raw mut kept_inner_fn.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &raw const inner_fn,
                );
                let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info::<Function, JSReceiver>(inner_fn);
                check!(SharedFunctionInfo::has_scope_info(inner_sfi.arrow()), c"inner_sfi->HasScopeInfo()");
                check!(
                    ScopeInfo::has_inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow()),
                    c"inner_sfi->scope_info()->HasInferredFunctionName()"
                );
                let inferred = TaggedObject::from_tagged_impl(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow())
                        .base
                        .base,
                );
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    HeapLayout::in_read_only_space(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, objects::Object>(inferred)
                    ),
                    c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
                // Age all compiled SFIs so top-level and o.copyWithin flush bytecode
                // while o.copyWithin retains its ScopeInfo (and old_script stays in the
                // compilation cache).
                let old_script = cast::<TaggedHeapObject, Tagged<script::Script>, script::Script, HeapObject>(
                    SharedFunctionInfo::script(
                        MergeDeserializedCodeTest::get_shared_function_info::<Script, JSFunction>(script).arrow(),
                    ),
                );
                let mut k: u32 = 0;
                while k < *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    script::Script::infos(old_script.arrow()).arrow() as *const FixedArrayBase,
                )) {
                    let mut ho = TaggedHeapObject::new();
                    if <TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                        script::Script::infos(old_script.arrow()).arrow()
                            as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                        k,
                    )
                    .base
                    .get_heap_object_if_weak_weak(&raw mut ho)
                        && is::<
                            TaggedHeapObject,
                            CastTraitsImpl<SharedFunctionInfo>,
                            HeapObject,
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            CastTraitsSharedFunctionInfo,
                            (),
                            false,
                            (),
                            (),
                            (),
                            (),
                        >(ho)
                    {
                        let sfi =
                            cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(ho);
                        if SharedFunctionInfo::is_compiled(sfi.arrow()) {
                            SharedFunctionInfo::ensure_old_for_testing(sfi);
                        }
                    }
                    k += 1;
                }
            }
            {
                rt::object!(
                    no_css = DisableConservativeStackScanningScopeForTesting::construct(isolate::Isolate::heap_mut(
                        i_isolate
                    ))
                );
                invoke_major_gc(i_isolate);
                invoke_major_gc(i_isolate);
            }
            // 3. Start background code-cache deserialization and set up the merge task
            // against old_script (whose top-level SFI is flushed).
            rt::object!(
                deserialize_thread = DeserializeThread::construct(ScriptCompiler::start_consuming_code_cache(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    make_unique_0_cached_data(
                        (*heap_name_cache.arrow()).data,
                        (*heap_name_cache.arrow()).length,
                        BufferPolicy::BufferNotOwned
                    )
                ))
            );
            check!(Thread::start(deserialize_thread as *mut Thread), c"deserialize_thread.Start()");
            Thread::join(deserialize_thread as *mut Thread);
            rt::scoped!(unique_ptr<ConsumeCodeCacheTask, default_delete<ConsumeCodeCacheTask>>, task = DeserializeThread::take_task(deserialize_thread));
            ConsumeCodeCacheTask::source_text_available(
                task.arrow(),
                DeserializeTest::isolate(&raw mut (*this).base.base),
                DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE.p() as *const i8),
                &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
            );
            check!(
                ConsumeCodeCacheTask::should_merge_with_existing_script(task.arrow()),
                c"task->ShouldMergeWithExistingScript()"
            );
            // 4. Recompile top-level and G on old_script so CreateCodeCache will
            // serialize old_script -> G -> o.copyWithin's SFI -> ScopeInfo, while
            // o.copyWithin itself remains uncompiled with its ReadOnlySpace
            // inferred_function_name.
            rt::scoped!(Global<UnboundScript>, script_for_cache = Global::<UnboundScript>::new());
            {
                let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let mut origin = PersistentScriptOrigin::as_script_origin(&raw const default_origin);
                let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    DeserializeTest::context(&raw mut (*this).base.base),
                    DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE.p() as *const i8),
                    &raw mut origin,
                ));
                check!(
                    !Script::run(
                        Local::<Script>::arrow(&raw const script),
                        DeserializeTest::context(&raw mut (*this).base.base)
                    )
                    .is_empty(),
                    c"!script->Run(context()).IsEmpty()"
                );
                let inner_val = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"G".as_ptr());
                check!(Value::is_function(Local::<Value>::arrow(&raw const inner_val)), c"inner_val->IsFunction()");
                PersistentBase::<UnboundScript>::reset_with_isolate(
                    &raw mut script_for_cache.base,
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    &Script::get_unbound_script(Local::<Script>::arrow(&raw const script)),
                );
                let inner_sfi =
                    MergeDeserializedCodeTest::get_shared_function_info::<Function, JSReceiver>(PersistentBase::<
                        Function,
                    >::get(
                        &raw const kept_inner_fn.base,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    ));
                check!(!SharedFunctionInfo::has_bytecode_array(inner_sfi.arrow()), c"!inner_sfi->HasBytecodeArray()");
                check!(SharedFunctionInfo::has_scope_info(inner_sfi.arrow()), c"inner_sfi->HasScopeInfo()");
                check!(HeapLayout::in_read_only_space(cast::<TaggedUnion<Union<crate::src::objects::string::String, Undefined>>, TaggedHeapObject, HeapObject, Union<crate::src::objects::string::String, Undefined>>(ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow()))), c"i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>( inner_sfi->scope_info()->inferred_function_name()))");
            }
            // 5. Run CreateCodeCache on the main thread while pausing right before
            // output_raw_data copies ScopeInfo raw bytes, and execute the background
            // merge (which mutates ScopeInfo::inferred_function_name to the heap string
            // "G.copyWithin") during that pause.
            {
                rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
                rt::object!(armed = Semaphore::construct(0));
                rt::object!(merge_thread = RaceMergeThread::construct(task.get(), armed));
                check!(Thread::start(merge_thread as *mut Thread), c"merge_thread.Start()");
                Semaphore::wait(armed);
                {
                    let _handle_scope =
                        rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                    unique_ptr::<CachedData, default_delete<CachedData>>::reset::<()>(
                        &raw mut raced_cache,
                        ScriptCompiler::create_code_cache(PersistentBase::<UnboundScript>::get(
                            &raw const script_for_cache.base,
                            DeserializeTest::isolate(&raw mut (*this).base.base),
                        )),
                    );
                }
                Thread::join(merge_thread as *mut Thread);
            }
            // Verify the background merge actually overwrote inferred_function_name
            // with the mutable heap string "G.copyWithin".
            {
                let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
                let inner_sfi =
                    MergeDeserializedCodeTest::get_shared_function_info::<Function, JSReceiver>(PersistentBase::<
                        Function,
                    >::get(
                        &raw const kept_inner_fn.base,
                        DeserializeTest::isolate(&raw mut (*this).base.base),
                    ));
                let inferred = TaggedObject::from_tagged_impl(
                    ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow())
                        .base
                        .base,
                );
                check!(is_string(inferred), c"i::IsString(inferred)");
                check!(
                    !HeapLayout::in_read_only_space(
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, objects::Object>(inferred)
                    ),
                    c"!i::HeapLayout::InReadOnlySpace(i::Cast<i::HeapObject>(inferred))"
                );
            }
            check_not_null!(raced_cache.get(), c"(raced_cache.get()) != nullptr");
        }
        // 6. Isolate 1 (and its heap string "G.copyWithin") is now disposed.
        // Deserialize raced_cache in a fresh Isolate 2 and verify ScopeInfo is
        // valid and passes heap verification.
        {
            rt::object!(scope = IsolateAndContextScope::construct(&raw mut (*this).base.base));
            let i_isolate = DeserializeTest::isolate(&raw mut (*this).base.base) as *mut isolate::Isolate;
            // Match the GC flags active during create_code_cache so the code-cache flag
            // hash check succeeds.
            rt::object!(manual_gc_scope = ManualGCScope::construct(i_isolate));
            rt::scoped!(
                PersistentScriptOrigin,
                default_origin = PersistentScriptOrigin::new(
                    DeserializeTest::isolate(&raw mut (*this).base.base),
                    Local::<Value>::from_local(DeserializeTest::new_string(
                        &raw mut (*this).base.base,
                        c"http://example.com/race.js".as_ptr()
                    ))
                )
            );
            let _handle_scope = rt::scoped(HandleScope::new(DeserializeTest::isolate(&raw mut (*this).base.base)));
            rt::scoped!(
                ScriptCompilerSource,
                source = ScriptCompilerSource::with_origin(
                    DeserializeTest::new_string(&raw mut (*this).base.base, TEST_BODY_SOURCE.p() as *const i8),
                    &PersistentScriptOrigin::as_script_origin(&raw const default_origin),
                    unique_ptr::<CachedData, default_delete<CachedData>>::release(&raw mut raced_cache),
                    std::ptr::null_mut::<ConsumeCodeCacheTask>()
                )
            );
            let script = MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
                DeserializeTest::context(&raw mut (*this).base.base),
                &raw mut source,
                ScriptCompiler::CONSUME_CODE_CACHE,
                NoCacheReason::NoCacheNoReason,
            ));
            check!(
                !(*ScriptCompilerSource::get_cached_data(&raw const source)).rejected,
                c"!source.GetCachedData()->rejected"
            );
            check!(
                !Script::run(
                    Local::<Script>::arrow(&raw const script),
                    DeserializeTest::context(&raw mut (*this).base.base)
                )
                .is_empty(),
                c"!script->Run(context()).IsEmpty()"
            );
            let inner_val = DeserializeTest::run_global_func(&raw mut (*this).base.base, c"G".as_ptr());
            check!(Value::is_function(Local::<Value>::arrow(&raw const inner_val)), c"inner_val->IsFunction()");
            let inner_fn = inner_val.as_function();
            let inner_sfi = MergeDeserializedCodeTest::get_shared_function_info::<Function, JSReceiver>(inner_fn);
            check!(SharedFunctionInfo::has_scope_info(inner_sfi.arrow()), c"inner_sfi->HasScopeInfo()");
            check!(
                ScopeInfo::has_inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow()),
                c"inner_sfi->scope_info()->HasInferredFunctionName()"
            );
            let inferred = TaggedObject::from_tagged_impl(
                ScopeInfo::inferred_function_name(SharedFunctionInfo::scope_info(inner_sfi.arrow()).arrow()).base.base,
            );
            check!(is_string(inferred), c"i::IsString(inferred)");
            rt::scoped!(UniquePtrArray_2<[i8; 0], *mut i8>, name_cstr = crate::src::objects::string::String::to_c_string(cast::<TaggedObject, Tagged<crate::src::objects::string::String>, crate::src::objects::string::String, objects::Object>(inferred).arrow(), std::ptr::null_mut::<usize>()));
            let name_view = string_view::from_s(name_cstr.get());
            check!(
                eq(name_view, string_view::of(c"G.copyWithin")) || eq(name_view, string_view::of(c"copyWithin")),
                c"name_view == \"G.copyWithin\" || name_view == \"copyWithin\""
            );
            let stack_val = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
                Local::<Function>::arrow(&raw const inner_fn),
                DeserializeTest::context(&raw mut (*this).base.base),
                Local::<Value>::from_local_primitive(undefined(DeserializeTest::isolate(&raw mut (*this).base.base))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ));
            check!(Value::is_string(Local::<Value>::arrow(&raw const stack_val)), c"stack_val->IsString()");
        }
    }
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_merge_deserialized_code_test_concurrent_scope_info_mutation_during_code_cache_serialization_test_test_info()
 {
    *MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_TEST_INFO
        .start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MergeDeserializedCodeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConcurrentScopeInfoMutationDuringCodeCacheSerialization".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1702)).0, get_type_id_merge_deserialized_code_test(), SuiteApiResolver::<MergeDeserializedCodeTest>::get_set_up_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1702), SuiteApiResolver::<MergeDeserializedCodeTest>::get_tear_down_case_or_suite(c"../../test/unittests/api/deserialize-unittest.cc".as_ptr(), 1702), UniquePtrMergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest>, UniquePtrMergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest>(TestFactoryImpl::<MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest>::new_merge_deserialized_code_test_concurrent_scope_info_mutation_during_code_cache_serialization_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_SOURCE: rt::Const<[i8; 189]> = rt::Const::new(rt::chars(b"var G;\n(function setG(fn) { G = fn; })(\n  (function G() {\n    return {\n      copyWithin: function() {\n        eval('');\n        return new Error().stack;\n      }\n    }.copyWithin;\n  })\n);\n"));

/// 5. Run CreateCodeCache on the main thread while pausing right before
/// output_raw_data copies ScopeInfo raw bytes, and execute the background
/// merge (which mutates ScopeInfo::inferred_function_name to the heap string
/// "G.copyWithin") during that pause.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaceMergeThread {
    pub base: Thread,
    pub task: *mut ConsumeCodeCacheTask,
    pub armed: *mut Semaphore,
}

impl RaceMergeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ConsumeCodeCacheTask, armed: *mut Semaphore) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"RaceMergeThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(RACE_MERGE_THREAD_VTABLE);
        (*this).task = task;
        (*this).armed = armed;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        SynchronizationPointSupport::request_block_at(
            SynchronizationPointSupport::get(),
            &mut rt::scoped(string::with_s(c"SerializerOutputRawDataScopeInfo".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            TimeDelta::from_seconds(10),
        );
        Semaphore::signal((*this).armed);
        check!(SynchronizationPointSupport::wait_until_blocked(SynchronizationPointSupport::get(), string_view::of(c"SerializerOutputRawDataScopeInfo"), TimeDelta::from_seconds(10)), c"base::SynchronizationPointSupport::Get()->WaitUntilBlocked( \"SerializerOutputRawDataScopeInfo\", base::TimeDelta::FromSeconds(10))");
        ConsumeCodeCacheTask::merge_with_existing_script((*this).task);
        check!(
            SynchronizationPointSupport::resume(
                SynchronizationPointSupport::get(),
                string_view::of(c"SerializerOutputRawDataScopeInfo")
            ),
            c"base::SynchronizationPointSupport::Get()->Resume( \"SerializerOutputRawDataScopeInfo\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RaceMergeThreadVtable {
    pub destroy: unsafe fn(*mut RaceMergeThread),
    pub delete: unsafe fn(*mut RaceMergeThread),
    pub run: unsafe fn(*mut RaceMergeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut RaceMergeThread),
    pub dispatch: unsafe fn(*mut RaceMergeThread),
}

impl rt::Destroy for RaceMergeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut RaceMergeThread) { RaceMergeThread::destroy(this) }
}

pub static RACE_MERGE_THREAD_VTABLE: rt::Const<(rt::VTable<RaceMergeThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RaceMergeThreadVtable {
        destroy: RaceMergeThread::destroy,
        delete: |p0| unsafe {
            RaceMergeThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: RaceMergeThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[cfg(feature = "unittests")]
impl MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MergeDeserializedCodeTest::construct(this as *mut MergeDeserializedCodeTest);
        *(this as *mut *const rt::Table) = rt::table!(
            MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_VTABLE
        );
        // Regression test for crbug.com/589815794:
        // Serializer::ObjectSerializer::VisitPointers must not coalesce ReadOnlySpace
        // slots into output_raw_data runs, because BackgroundMergeTask can concurrently
        // overwrite ScopeInfo::inferred_function_name with a mutable heap string
        // between VisitPointers and output_raw_data's put_raw, leaving a raw dangling
        // compressed heap pointer in the serialized code cache.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MergeDeserializedCodeTest::destroy(this as *mut MergeDeserializedCodeTest);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable {
    pub destroy: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub delete: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub set_up: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub tear_down: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub test_body: unsafe fn(*mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest),
    pub setup: unsafe fn(
        *mut MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

#[cfg(feature = "unittests")]
pub static MERGE_DESERIALIZED_CODE_TEST_CONCURRENT_SCOPE_INFO_MUTATION_DURING_CODE_CACHE_SERIALIZATION_TEST_VTABLE:
    rt::Const<(rt::VTable<MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTestVtable {
            destroy: MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest::destroy,
            delete: |p0| unsafe {
                MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MergeDeserializedCodeTestConcurrentScopeInfoMutationDuringCodeCacheSerializationTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
