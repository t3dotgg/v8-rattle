// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-utils.cc, test/unittests/test-utils.h

use crate::experimental::fuzztests::modules_fuzztest::WithModuleFeatureFlagsMixin;
use crate::imports::strcmp;
use crate::include::{v8_initialization, v8_maybe, v8_object, v8_primitive};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{CrashKeySize, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, TracingController};
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResourceBase, NewStringType, Number, SharedMemoryUsageRecorder,
    Utf8Value,
};
use crate::include::v8_script::{
    CachedData, ConsumeCodeCacheTask, NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, ScriptStreamingTask,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::hash_table::{__hash_const_iterator, __hash_iterator, __hash_node};
use crate::lib::map::MapI32String;
use crate::lib::memory::{Delete, allocator, default_delete, eq_unique_ptr, make_unique, make_unique_2, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsU16, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::unordered_map::{
    UnorderedMapCrashKeyStoreEntry, __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{PairStringBasicStringCrashKeyStoreEntry, PairStringHashValueTypeHashMapIteratorBool};
use crate::lib::vector::vector;
use crate::opaque::HashValueTypeCrashKeyStoreEntry;
use crate::src::api::api::{DataV2, Utils, validate_callback_info_value};
use crate::src::base::lazy_instance;
use crate::src::base::logging::{check, check_eq, check_not_null, check_null, cmp_eq_impl_ptr, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::{
    PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize, SharedFlag,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationSpace, DeoptimizeKind, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{new_default_platform, pump_message_loop};
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::logging::log::CodeEventLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_promise::JSPromise;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor, TransitionsAccessorEncoding};
use crate::src::objects::union::JSAny;
use crate::src::utils::allocation::new_array;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::api::interceptor_unittest::InterceptorData;
use crate::test_::unittests::copies::lib::tuple::TupleValueTypeSharedFlagSharedFlagTag;
use crate::test_::unittests::execution::microtask_queue_unittest::WithFinalizationRegistryMixin;
use crate::test_::unittests::heap::cppgc_js::{unified_heap_snapshot_unittest, unified_heap_utils};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap, WithCppHeapWithCustomSpace,
};
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction;
use crate::test_::unittests::heap::heap_utils::{
    TestWithHeapInternals, WithCppHeap, WithHeapInternals,
    WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap, WithHeapInternalsWithCppHeapWithCustomSpace,
    WithHeapInternalsWithCppHeapWithCustomSpace_2,
};
use crate::test_::unittests::heap::memory_measurement_unittest::WithMockPlatformMixin;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin;
use crate::test_::unittests::heap::shared_heap_unittest::WithEmptySharedHeapFlagsMixin;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin;
use crate::test_::unittests::libplatform::single_threaded_default_platform_unittest::WithSingleThreadedDefaultPlatformMixin;
use crate::test_::unittests::wasm::{streaming_compilation_unittest, wasm_metrics_unittest};
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{Construct, Destroy};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, TestWithParam, WithParamInterfaceVtable,
};
use rt::offset_of;

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_CONFIG_TAG: u16 = 14;

const _: () = assert!((TEST_CONFIG_TAG as i32) < 40);

/// Used for wrapping passing raw pointers to Api callbacks.
pub unsafe fn make_data(isolate: *mut Isolate, pointer: *mut rt::c_void) -> Local<External> {
    External::make(isolate, pointer, TEST_CONFIG_TAG)
}

/// Unwraps raw pointer passed to Api callbacks.
pub unsafe fn get_data<TCallbackInfo: Copy, const N: u32>(info: *const TCallbackInfo) -> *mut InterceptorData
where
    TCallbackInfo: DataV2<N>,
{
    let data = <TCallbackInfo as DataV2<N>>::data_v2(info);
    External::value(External::cast(Local::<Data>::deref(&raw const data)), TEST_CONFIG_TAG) as *mut InterceptorData
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin<TMixin> {
    pub base: TMixin,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

pub type TestWithPlatform = WithDefaultPlatformMixin<Test>;

pub type WithDefaultPlatformMixinValueType =
    WithDefaultPlatformMixin<TestWithParam<tuple<ValueType, bool, SharedFlag>>>;

pub type TestJSSharedMemoryWithPlatform = WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin>;

pub type SharedHeapEmptyTestPlatform = WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin>;

impl TestWithPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn platform(this: *const Self) -> *mut Platform { (*this).platform.get() }
}

impl WithDefaultPlatformMixinValueType {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<tuple<ValueType, bool, SharedFlag>>::construct(
            this as *mut TestWithParam<tuple<ValueType, bool, SharedFlag>>,
        );
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy(
            this as *mut TestWithParam<tuple<ValueType, bool, SharedFlag>>,
        );
    }
}

impl WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::construct(
            this as *mut TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
        );
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE);
        (*this).base.base_with_param_interface.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(
            this as *mut TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>,
        );
    }
}

impl WithDefaultPlatformMixin<TestWithParam<AddressType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<AddressType>::construct(this as *mut TestWithParam<AddressType>);
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE, 1);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE, 1);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<AddressType>::destroy(this as *mut TestWithParam<AddressType>);
    }
}

impl WithDefaultPlatformMixin<TestWithParam<CompileType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<CompileType>::construct(this as *mut TestWithParam<CompileType>);
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE, 1);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base_test.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base_with_param_interface.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE, 1);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<CompileType>::destroy(this as *mut TestWithParam<CompileType>);
    }
}

impl WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithModuleFeatureFlagsMixin::construct(this as *mut WithModuleFeatureFlagsMixin);
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithModuleFeatureFlagsMixin::destroy(this as *mut WithModuleFeatureFlagsMixin);
    }
}

impl TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithJSSharedMemoryFeatureFlagsMixin::construct(this as *mut WithJSSharedMemoryFeatureFlagsMixin);
        (*this).base.base.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithJSSharedMemoryFeatureFlagsMixin::destroy(this as *mut WithJSSharedMemoryFeatureFlagsMixin);
    }
}

impl WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithShadowRealmFeatureFlagsMixin::construct(this as *mut WithShadowRealmFeatureFlagsMixin);
        (*this).base.base.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithShadowRealmFeatureFlagsMixin::destroy(this as *mut WithShadowRealmFeatureFlagsMixin);
    }
}

impl WithDefaultPlatformMixin<WithSmallHeapFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithSmallHeapFlagsMixin::construct(this as *mut WithSmallHeapFlagsMixin);
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithSmallHeapFlagsMixin::destroy(this as *mut WithSmallHeapFlagsMixin);
    }
}

impl SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithEmptySharedHeapFlagsMixin::construct(this as *mut WithEmptySharedHeapFlagsMixin);
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE);
        (*this).platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        unique_ptr::<Platform, default_delete<Platform>>::assign_move::<(), (), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::<TracingController, default_delete<TracingController>>::new(),
                PriorityMode::DontApply,
            ))
            .0,
        );
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing((*this).platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).freeze_flags_after_init, false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE);
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        unique_ptr::<Platform, default_delete<Platform>>::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithEmptySharedHeapFlagsMixin::destroy(this as *mut WithEmptySharedHeapFlagsMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub setup: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type TestWithPlatformVtable = WithDefaultPlatformMixinVtable<Test>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE: rt::Const<(rt::VTable<TestWithPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithPlatformVtable {
            destroy: TestWithPlatform::destroy,
            delete: |p0| unsafe {
                TestWithPlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithDefaultPlatformMixinVtable_2 =
    WithDefaultPlatformMixinVtable<TestWithParam<tuple<ValueType, bool, SharedFlag>>>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2 {
            destroy: WithDefaultPlatformMixinValueType::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinValueType::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixinValueType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                        as *mut WithDefaultPlatformMixinValueType,
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixinValueType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                        as *mut WithDefaultPlatformMixinValueType,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>> {
            destroy: WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                        base.base_with_param_interface
                    ))
                        as *mut WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                        base.base_with_param_interface
                    ))
                        as *mut WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>> {
            destroy: WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<AddressType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixin<TestWithParam<AddressType>>)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixin<TestWithParam<AddressType>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>> {
            destroy: WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixin<TestWithParam<CompileType>>)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixin<TestWithParam<CompileType>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin> {
        destroy: WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestJSSharedMemoryWithPlatformVtable = WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithPlatformVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithPlatformVtable {
        destroy: TestJSSharedMemoryWithPlatform::destroy,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin> {
        destroy: WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin> {
        destroy: WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type SharedHeapEmptyTestPlatformVtable = WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTestPlatformVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedHeapEmptyTestPlatformVtable {
        destroy: SharedHeapEmptyTestPlatform::destroy,
        delete: |p0| unsafe {
            SharedHeapEmptyTestPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(TestWithPlatform as Destroy: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithJSSharedMemoryFeatureFlagsMixin {
    pub base: Test,
}

impl WithJSSharedMemoryFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).shared_strings, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithJSSharedMemoryFeatureFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin),
    pub delete: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin),
    pub set_up: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin),
    pub tear_down: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin),
    pub test_body: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin),
    pub setup: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithJSSharedMemoryFeatureFlagsMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithJSSharedMemoryFeatureFlagsMixinVtable {
        destroy: WithJSSharedMemoryFeatureFlagsMixin::destroy,
        delete: |p0| unsafe {
            WithJSSharedMemoryFeatureFlagsMixin::destroy(p0);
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
pub struct WithShadowRealmFeatureFlagsMixin {
    pub base: Test,
}

impl WithShadowRealmFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).harmony_shadow_realm, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithShadowRealmFeatureFlagsMixinVtable {
    pub destroy: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin),
    pub delete: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin),
    pub set_up: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin),
    pub tear_down: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin),
    pub test_body: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin),
    pub setup: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithShadowRealmFeatureFlagsMixinVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithShadowRealmFeatureFlagsMixinVtable {
        destroy: WithShadowRealmFeatureFlagsMixin::destroy,
        delete: |p0| unsafe {
            WithShadowRealmFeatureFlagsMixin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CountersMode {
    NoCounters,
    EnableCounters,
}

/// RAII-like Isolate instance wrapper.
///
/// It is the caller's responsibility to ensure that the shared Isolate outlives
/// all client Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper {
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub counter_map: unique_ptr<MapI32String, default_delete<MapI32String>>,
    pub isolate: *mut Isolate,
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn set_cpp_heap_for_next_isolate(mut cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>) {
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        unique_ptr::<CppHeap, default_delete<CppHeap>>::assign_move::<(), (), ()>(CPP_HEAP.p(), &raw mut cpp_heap);
    }
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWithContextWrapper {
    pub isolate_wrapper: IsolateWrapper,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
    pub context: Local<Context>,
    pub context_scope: ContextScope,
}

impl IsolateWithContextWrapper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ContextScope::destroy(&raw mut (*this).context_scope);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, false);
        (*this).isolate_scope = IsolateScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper));
        (*this).handle_scope = HandleScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper));
        (*this).context = Context::make(
            IsolateWrapper::isolate(&raw const (*this).isolate_wrapper),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        ContextScope::construct(&raw mut (*this).context_scope, (*this).context);
    }

    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        Self::v8_isolate(this) as *mut isolate::Isolate
    }
}

impl rt::Destroy for IsolateWithContextWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWithContextWrapper) { IsolateWithContextWrapper::destroy(this) }
}

///
/// A set of mixins from which the test fixtures will be constructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin<TMixin, const COUNTERS_MODE: u32> {
    pub base: TMixin,
    pub isolate_wrapper: IsolateWrapper,
}

impl WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_default_platform_mixin_enable_counters(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_default_platform_mixin_enable_counters(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::EnableCounters, true);
    }
}

impl WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_default_platform_mixin_no_counters(this: *mut Self) {
        (*this).base.base.vptr =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_default_platform_mixin_no_counters(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_compile_type(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy(
            this as *mut WithDefaultPlatformMixin<TestWithParam<CompileType>>,
        );
    }

    #[inline]
    pub unsafe fn construct_compile_type(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam<CompileType>>::construct(
            this as *mut WithDefaultPlatformMixin<TestWithParam<CompileType>>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_module_feature_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_module_feature_flags_mixin(this: *mut Self) {
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        TestJSSharedMemoryWithPlatform::destroy(this as *mut TestJSSharedMemoryWithPlatform);
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(this: *mut Self) {
        TestJSSharedMemoryWithPlatform::construct(this as *mut TestJSSharedMemoryWithPlatform);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_shadow_realm_feature_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_shadow_realm_feature_flags_mixin(this: *mut Self) {
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_shared_heap_empty_test_platform(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        SharedHeapEmptyTestPlatform::destroy(this as *mut SharedHeapEmptyTestPlatform);
    }

    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(this: *mut Self) {
        SharedHeapEmptyTestPlatform::construct(this as *mut SharedHeapEmptyTestPlatform);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_single_threaded_default_platform_mixin(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithSingleThreadedDefaultPlatformMixin::destroy(this as *mut WithSingleThreadedDefaultPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct_test_with_single_threaded_default_platform_mixin(this: *mut Self) {
        WithSingleThreadedDefaultPlatformMixin::construct(this as *mut WithSingleThreadedDefaultPlatformMixin);
        (*this).base.base.vptr = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapWithCustomSpace::destroy(this as *mut WithCppHeapWithCustomSpace);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithCppHeapWithCustomSpace::construct(this as *mut WithCppHeapWithCustomSpace);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithMockPlatformMixin::destroy(this as *mut WithMockPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_mock_platform_mixin(this: *mut Self) {
        WithMockPlatformMixin::construct(this as *mut WithMockPlatformMixin);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeap::<TestWithPlatform>::destroy(this as *mut WithCppHeap<TestWithPlatform>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(this: *mut Self) {
        WithCppHeap::<TestWithPlatform>::construct(this as *mut WithCppHeap<TestWithPlatform>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl
    WithIsolateMixin<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_small_heap_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::destroy(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_small_heap_flags_mixin(this: *mut Self) {
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::construct(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_stress_compaction(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeap::<WithStressCompaction>::destroy(this as *mut WithCppHeap<WithStressCompaction>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(this: *mut Self) {
        WithCppHeap::<WithStressCompaction>::construct(this as *mut WithCppHeap<WithStressCompaction>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeap::<WithMemoryReducerMockPlatformMixin>::destroy(
            this as *mut WithCppHeap<WithMemoryReducerMockPlatformMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        WithCppHeap::<WithMemoryReducerMockPlatformMixin>::construct(
            this as *mut WithCppHeap<WithMemoryReducerMockPlatformMixin>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapWithAllocationBeforeConfigureHeap::destroy(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        WithCppHeapWithAllocationBeforeConfigureHeap::construct(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::destroy(
            this as *mut unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::construct(
            this as *mut unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        wasm_metrics_unittest::WithMockPlatformMixin::destroy(
            this as *mut wasm_metrics_unittest::WithMockPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        wasm_metrics_unittest::WithMockPlatformMixin::construct(
            this as *mut wasm_metrics_unittest::WithMockPlatformMixin,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        streaming_compilation_unittest::WithMockPlatformMixin::destroy(
            this as *mut streaming_compilation_unittest::WithMockPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        streaming_compilation_unittest::WithMockPlatformMixin::construct(
            this as *mut streaming_compilation_unittest::WithMockPlatformMixin,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE);
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WasmUninitializedTestBase::destroy(this as *mut WasmUninitializedTestBase);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(this: *mut Self) {
        WasmUninitializedTestBase::construct(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE);
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl<TMixin: Copy, const COUNTERS_MODE: u32> WithIsolateMixin<TMixin, COUNTERS_MODE> {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixinVtable<TMixin, const COUNTERS_MODE: u32> {
    pub destroy: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub delete: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub set_up: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub tear_down: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub test_body: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub setup: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<TestWithPlatform, { CountersMode::EnableCounters as u32 }> { destroy: WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_enable_counters, delete: |p0| unsafe {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_enable_counters(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<TestWithPlatform, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<TestWithPlatform, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_no_counters, delete: |p0| unsafe {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_no_counters(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixinVtable::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        > {
            destroy: WithIsolateMixin::<
                WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                { CountersMode::NoCounters as u32 },
            >::destroy_compile_type,
            delete: |p0| unsafe {
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::destroy_compile_type(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::destroy_compile_type((p0 as *mut u8).sub(offset_of!(
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >,
                    base.base.base_with_param_interface
                ))
                    as *mut WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >)
            },
            delete: |p0| unsafe {
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::destroy_compile_type((p0 as *mut u8).sub(offset_of!(
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >,
                    base.base.base_with_param_interface
                ))
                    as *mut WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_module_feature_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_module_feature_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_js_shared_memory_with_platform, delete: |p0| unsafe {
        WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_js_shared_memory_with_platform(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_shadow_realm_feature_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_shadow_realm_feature_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::destroy_shared_heap_empty_test_platform, delete: |p0| unsafe {
        WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::destroy_shared_heap_empty_test_platform(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                WithIsolateMixinVtable::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
                    destroy: WithIsolateMixin::<
                        WithSingleThreadedDefaultPlatformMixin,
                        { CountersMode::NoCounters as u32 },
                    >::destroy_test_with_single_threaded_default_platform_mixin,
                    delete: |p0| unsafe {
                        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_single_threaded_default_platform_mixin(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                    tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                    test_body: |p0| rt::pure_virtual(),
                    setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
                },
        },
    ),
);

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_custom_space, delete: |p0| unsafe {
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_mock_platform_mixin, delete: |p0| unsafe {
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_mock_platform_mixin(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap, delete: |p0| unsafe {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_small_heap_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_small_heap_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    WithIsolateMixinVtable::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }> {
                        destroy: WithIsolateMixin::<
                            WithCppHeap<WithStressCompaction>,
                            { CountersMode::NoCounters as u32 },
                        >::destroy_test_with_platform_with_stress_compaction,
                        delete: |p0| unsafe {
                            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_stress_compaction(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                        test_body: |p0| rt::pure_virtual(),
                        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
                    },
            },
        ),
    );

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateMixinVtable::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }> {
            destroy: WithIsolateMixin::<
                WithCppHeap<WithMemoryReducerMockPlatformMixin>,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin,
            delete: |p0| unsafe {
                WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE: rt::Const<
    (
        rt::VTable<
            WithIsolateMixinVtable<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateMixinVtable::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
            destroy: WithIsolateMixin::<
                WithCppHeapWithAllocationBeforeConfigureHeap,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap,
            delete: |p0| unsafe {
                WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtable::<
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtable::<
        streaming_compilation_unittest::WithMockPlatformMixin,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe {
            streaming_compilation_unittest::WithMockPlatformMixin::tear_down(
                p0 as *mut streaming_compilation_unittest::WithMockPlatformMixin,
            )
        },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateMixinVtable::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
            destroy: WithIsolateMixin::<
                wasm_metrics_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin,
            delete: |p0| unsafe {
                WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe {
                wasm_metrics_unittest::WithMockPlatformMixin::tear_down(
                    p0 as *mut wasm_metrics_unittest::WithMockPlatformMixin,
                )
            },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateMixinVtable<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixinVtable::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }> { destroy: WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin, delete: |p0| unsafe {
        WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin<TMixin> {
    pub base: TMixin,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
}

impl WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin_enable_counters(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_enable_counters(this as *mut WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin_enable_counters(this: *mut Self) {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::construct_test_with_platform_with_default_platform_mixin_enable_counters(this as *mut WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::EnableCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::EnableCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
        ));
    }
}

pub type TestWithIsolate =
    WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>>;

impl TestWithIsolate {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin_no_counters(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_no_counters(this as *mut WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin_no_counters(this: *mut Self) {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_default_platform_mixin_no_counters(this as *mut WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE);
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ));
    }

    #[inline]
    pub unsafe fn make_name_isolate(
        isolate: *mut isolate::Isolate,
        str_: *const i8,
        suffix: i32,
    ) -> DirectHandle<String> {
        rt::local!(buffer, array<i8, 128>);
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 128>, 128>(buffer), c"%s%d".as_ptr(), rt::va!(str_, suffix));
        DirectHandle::from_handle(Self::make_string_isolate(isolate, array::<i8, 128>::data_mut(buffer)))
    }

    #[inline]
    pub unsafe fn make_name(this: *mut Self, str_: *const i8, suffix: i32) -> DirectHandle<String> {
        Self::make_name_isolate(Self::i_isolate(this), str_, suffix)
    }

    #[inline]
    pub unsafe fn make_string_isolate(isolate: *mut isolate::Isolate, str_: *const i8) -> Handle<String> {
        let factory = isolate::Isolate::factory(isolate);
        Factory::internalize_utf8_string(factory, string_view::from_s(str_))
    }

    #[inline]
    pub unsafe fn make_string(this: *mut Self, str_: *const i8) -> Handle<String> {
        Self::make_string_isolate(Self::i_isolate(this), str_)
    }

    #[inline]
    pub unsafe fn get_global_isolate(isolate: *mut isolate::Isolate, name: *const i8) -> DirectHandle<JSFunction> {
        let str_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            isolate::Isolate::factory(isolate),
            string_view::from_s(name),
        ));
        let value = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_handle_js_global_object(isolate::Isolate::global_object(isolate)),
                DirectHandle::<Name>::from_direct_handle(str_name),
            )
            .to_handle_checked(),
        );
        cast::<DirectHandle<Object>, DirectHandle<JSFunction>, JSFunction, Object>(value)
    }

    #[inline]
    pub unsafe fn get_global(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        Self::get_global_isolate(Self::i_isolate(this), name)
    }

    #[inline]
    pub unsafe fn try_run_js_isolate_context(
        isolate: *mut Isolate,
        context: Local<Context>,
        source: *const i8,
    ) -> MaybeLocal<Value> {
        Self::try_run_js_context(
            context,
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                isolate,
                source,
                NewStringType::Normal,
                -1,
            )),
        )
    }

    #[inline]
    pub unsafe fn run_js_external_one_byte_string_resource(
        this: *mut Self,
        source: *mut ExternalOneByteStringResource,
    ) -> Local<Value> {
        Self::run_js_string(
            this,
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_external_one_byte(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
                ),
                source,
            )),
        )
    }

    #[inline]
    pub unsafe fn compile_with_origin(
        this: *mut Self,
        source: Local<v8_primitive::String>,
        origin_url: Local<v8_primitive::String>,
        is_shared_cross_origin: bool,
    ) -> Local<Script> {
        let isolate = Isolate::get_current();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::<Value>::from_local(origin_url),
                0,
                0,
                is_shared_cross_origin,
                -1,
                Local::<Value>::new(),
                false,
                false,
                false,
                Local::<Data>::new()
            )
        );
        rt::scoped!(
            ScriptCompilerSource,
            script_source = ScriptCompilerSource::with_origin(
                source,
                origin,
                std::ptr::null_mut::<CachedData>(),
                std::ptr::null_mut::<ConsumeCodeCacheTask>()
            )
        );
        MaybeLocal::<Script>::to_local_checked(&mut ScriptCompiler::compile(
            Isolate::get_current_context(isolate),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
    }

    #[inline]
    pub unsafe fn new_number(this: *mut Self, value: f64) -> Local<Number> {
        Number::make_f64(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            value,
        )
    }

    #[inline]
    pub unsafe fn expect_string(this: *mut Self, code: *const i8, expected: *const i8) {
        let result = Self::run_js(this, code);
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), result));
        check_eq!(0, strcmp(expected, Utf8Value::deref_mut(utf8)), c"0 == strcmp(expected, *utf8)");
    }
}

pub type WithIsolateScopeMixinCompileType = WithIsolateScopeMixin<
    WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
>;

impl WithIsolateScopeMixinCompileType {
    #[inline]
    pub unsafe fn destroy_compile_type(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::destroy_compile_type(this as *mut WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_compile_type(this: *mut Self) {
        WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::construct_compile_type(this as *mut WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_module_feature_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>::destroy_test_with_module_feature_flags_mixin(this as *mut WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_module_feature_flags_mixin(this: *mut Self) {
        WithIsolateMixin::<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>::construct_test_with_module_feature_flags_mixin(this as *mut WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_js_shared_memory_with_platform(this as *mut WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(this: *mut Self) {
        WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::construct_test_js_shared_memory_with_platform(this as *mut WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            TestJSSharedMemoryWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            TestJSSharedMemoryWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_shadow_realm_feature_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_shadow_realm_feature_flags_mixin(
            this as *mut WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_shadow_realm_feature_flags_mixin(this: *mut Self) {
        WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_shadow_realm_feature_flags_mixin(
            this as *mut WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_shared_heap_empty_test_platform(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::destroy_shared_heap_empty_test_platform(this as *mut WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(this: *mut Self) {
        WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::construct_shared_heap_empty_test_platform(this as *mut WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            SharedHeapEmptyTestPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            SharedHeapEmptyTestPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl
    WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>
{
    #[inline]
    pub unsafe fn destroy_test_with_single_threaded_default_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_single_threaded_default_platform_mixin(this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_single_threaded_default_platform_mixin(this: *mut Self) {
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_test_with_single_threaded_default_platform_mixin(this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithSingleThreadedDefaultPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithSingleThreadedDefaultPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithSingleThreadedDefaultPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithSingleThreadedDefaultPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_custom_space(this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap_with_custom_space(this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_mock_platform_mixin(this: *mut Self) {
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap(this as *mut WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(this: *mut Self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap(this as *mut WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

pub type WithIsolateScopeMixinTest = WithIsolateScopeMixin<
    WithIsolateMixin<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    >,
>;

impl WithIsolateScopeMixinTest {
    #[inline]
    pub unsafe fn destroy_test_with_small_heap_flags_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_small_heap_flags_mixin(
            this as *mut WithIsolateMixin<
                WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_small_heap_flags_mixin(this: *mut Self) {
        WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_small_heap_flags_mixin(
            this as *mut WithIsolateMixin<
                WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
                { CountersMode::NoCounters as u32 },
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_stress_compaction(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_stress_compaction(this as *mut WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(this: *mut Self) {
        WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_stress_compaction(this as *mut WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeap<WithStressCompaction>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeap<WithStressCompaction>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(this as *mut WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(this as *mut WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeap<WithMemoryReducerMockPlatformMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeap<WithMemoryReducerMockPlatformMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeap<WithMemoryReducerMockPlatformMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeap<WithMemoryReducerMockPlatformMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this as *mut WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this as *mut WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeapWithAllocationBeforeConfigureHeap,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeapWithAllocationBeforeConfigureHeap,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeapWithAllocationBeforeConfigureHeap,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                WithCppHeapWithAllocationBeforeConfigureHeap,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this: *mut Self) {
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(this as *mut WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            wasm_metrics_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                wasm_metrics_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            wasm_metrics_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<
                wasm_metrics_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        ));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_isolate_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE);
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(this as *mut WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_isolate_mixin(this: *mut Self) {
        WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(this as *mut WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE);
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WasmUninitializedTestBase,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixin::<
            WasmUninitializedTestBase,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
        ));
    }
}

impl<T: Copy> WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin::<T, { CountersMode::NoCounters as u32 }>::v8_isolate(
            this as *const WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>,
        )
    }

    #[inline]
    pub unsafe fn run_js_context(this: *mut Self, context: Local<Context>, source: *const i8) -> Local<Value> {
        Self::run_js_context_string(
            this,
            context,
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                WithIsolateMixin::<T, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>,
                ),
                source,
                NewStringType::Normal,
                -1,
            )),
        )
    }

    #[inline]
    pub unsafe fn try_run_js(this: *mut Self, source: *const i8) -> MaybeLocal<Value> {
        Self::try_run_js_string(
            this,
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                WithIsolateMixin::<T, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>,
                ),
                source,
                NewStringType::Normal,
                -1,
            )),
        )
    }

    #[inline]
    pub unsafe fn invoke_minor_gc(this: *mut Self, isolate: *mut isolate::Isolate) {
        let iso: *mut isolate::Isolate = if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::collect_garbage(
            isolate::Isolate::heap_mut(iso),
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }

    #[inline]
    pub unsafe fn new_string(this: *mut Self, string: *const i8) -> Local<v8_primitive::String> {
        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
            WithIsolateMixin::<T, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>,
            ),
            string,
            NewStringType::Normal,
            -1,
        ))
    }

    #[inline]
    pub unsafe fn empty_message_queues(this: *mut Self) {
        while pump_message_loop(
            V8::get_current_platform(),
            WithIsolateMixin::<T, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>,
            ),
            MessageLoopBehavior::DoNotWait,
        ) {}
    }

    #[inline]
    pub unsafe fn run_js_context_string(
        this: *mut Self,
        context: Local<Context>,
        source: Local<v8_primitive::String>,
    ) -> Local<Value> {
        MaybeLocal::<Value>::to_local_checked(&mut Self::try_run_js_context(context, source))
    }
}

impl<T: Copy, const N: u32> WithIsolateScopeMixin<WithIsolateMixin<T, N>> {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>) as *mut isolate::Isolate
    }

    #[inline]
    pub unsafe fn run_js(this: *mut Self, source: *const i8) -> Local<Value> {
        Self::run_js_string(
            this,
            MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
                WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>),
                source,
                NewStringType::Normal,
                -1,
            )),
        )
    }

    #[inline]
    pub unsafe fn try_run_js_isolate(isolate: *mut Isolate, source: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        let context = Isolate::get_current_context(isolate);
        Self::try_run_js_context(context, source)
    }

    #[inline]
    pub unsafe fn try_run_js_context(
        context: Local<Context>,
        source: Local<v8_primitive::String>,
    ) -> MaybeLocal<Value> {
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::run(Local::<Script>::arrow(&raw const script), context)
    }

    #[inline]
    pub unsafe fn run_js_string(this: *mut Self, source: Local<v8_primitive::String>) -> Local<Value> {
        MaybeLocal::<Value>::to_local_checked(&mut Self::try_run_js_string(this, source))
    }

    #[inline]
    pub unsafe fn try_run_js_string(this: *mut Self, source: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        Self::try_run_js_isolate(WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>), source)
    }
}

impl<T: Copy>
    WithIsolateScopeMixin<WithIsolateMixin<WithDefaultPlatformMixin<T>, { CountersMode::NoCounters as u32 }>>
{
    #[inline]
    pub unsafe fn invoke_major_gc(this: *mut Self, isolate: *mut isolate::Isolate) {
        let iso: *mut isolate::Isolate = if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::collect_garbage(
            isolate::Isolate::heap_mut(iso),
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub setup: unsafe fn(*mut WithIsolateScopeMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    >,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            WithIsolateScopeMixinVtable::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>> {
                destroy: WithIsolateScopeMixin::<
                    WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
                >::destroy_test_with_platform_with_isolate_mixin_enable_counters,
                delete: |p0| unsafe {
                    WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::destroy_test_with_platform_with_isolate_mixin_enable_counters(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
    },
));

pub type TestWithIsolateVtable =
    WithIsolateScopeMixinVtable<WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>>;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<TestWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithIsolateVtable {
        destroy: TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters,
        delete: |p0| unsafe {
            TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateScopeMixinVtableCompileType = WithIsolateScopeMixinVtable<
    WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
>;

pub static WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableCompileType>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixinVtableCompileType {
            destroy: WithIsolateScopeMixinCompileType::destroy_compile_type,
            delete: |p0| unsafe {
                WithIsolateScopeMixinCompileType::destroy_compile_type(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateScopeMixinCompileType::destroy_compile_type(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                        as *mut WithIsolateScopeMixinCompileType,
                )
            },
            delete: |p0| unsafe {
                WithIsolateScopeMixinCompileType::destroy_compile_type(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                        as *mut WithIsolateScopeMixinCompileType,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_module_feature_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >::destroy_test_with_module_feature_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_js_shared_memory_with_platform,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_js_shared_memory_with_platform(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_shadow_realm_feature_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >::destroy_test_with_shadow_realm_feature_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
        >::destroy_shared_heap_empty_test_platform,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::destroy_shared_heap_empty_test_platform(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_single_threaded_default_platform_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_with_single_threaded_default_platform_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateScopeMixinVtable::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>> {
            destroy: WithIsolateScopeMixin::<
                WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_with_platform_with_mock_platform_mixin,
            delete: |p0| unsafe {
                WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_mock_platform_mixin(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_cpp_heap,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_cpp_heap(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateScopeMixinVtableTest = WithIsolateScopeMixinVtable<
    WithIsolateMixin<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    >,
>;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableTest>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableTest {
        destroy: WithIsolateScopeMixinTest::destroy_test_with_small_heap_flags_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixinTest::destroy_test_with_small_heap_flags_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_stress_compaction,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_with_platform_with_stress_compaction(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(
        rt::VTable<
            WithIsolateScopeMixinVtable<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe {
            wasm_metrics_unittest::WithMockPlatformMixin::tear_down(
                p0 as *mut wasm_metrics_unittest::WithMockPlatformMixin,
            )
        },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<
                WithIsolateMixin<
                    streaming_compilation_unittest::WithMockPlatformMixin,
                    { CountersMode::NoCounters as u32 },
                >,
            >::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe {
            streaming_compilation_unittest::WithMockPlatformMixin::tear_down(
                p0 as *mut streaming_compilation_unittest::WithMockPlatformMixin,
            )
        },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: WithIsolateScopeMixin::<
            WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
        >::destroy_wasm_uninitialized_test_base_with_isolate_mixin,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>::destroy_wasm_uninitialized_test_base_with_isolate_mixin(p0);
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
pub struct WithContextMixin<TMixin> {
    pub base: TMixin,
    pub context: Global<Context>,
}

pub type TestWithContext = WithContextMixin<TestWithIsolate>;

pub type TestJSSharedMemoryWithContext = WithContextMixin<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

pub type TestShadowRealmWithContext = WithContextMixin<
    WithIsolateScopeMixin<
        WithIsolateMixin<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
>;

pub type TestWithHeapInternalsAndContext = WithContextMixin<TestWithHeapInternals>;

impl
    WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>>
{
    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::construct_test_with_platform_with_isolate_mixin_enable_counters(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::destroy_test_with_platform_with_isolate_mixin_enable_counters(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>);
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_isolate_scope_mixin(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_isolate_scope_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

impl WithContextMixin<WithIsolateScopeMixinCompileType> {
    #[inline]
    pub unsafe fn construct_compile_type(this: *mut Self) {
        WithIsolateScopeMixinCompileType::construct_compile_type(this as *mut WithIsolateScopeMixinCompileType);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE, 1);
        (*this).context = Global::<Context>::new();
        let context =
            Context::make(
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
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
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy_compile_type(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE, 1);
        Context::exit(Local::<Context>::arrow(
            &PersistentBase::<Context>::get(
                &raw const (*this).context.base,
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(
                    this as *const WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >,
                ),
            ),
        ));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinCompileType::destroy_compile_type(this as *mut WithIsolateScopeMixinCompileType);
    }
}

impl TestJSSharedMemoryWithContext {
    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::construct_test_js_shared_memory_with_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::destroy_test_js_shared_memory_with_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>);
    }
}

impl TestShadowRealmWithContext {
    #[inline]
    pub unsafe fn construct_test(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::construct_test_with_shadow_realm_feature_flags_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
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
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_shadow_realm_feature_flags_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn v8_context_test(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                    { CountersMode::NoCounters as u32 },
                >,
            ),
        )
    }
}

impl WithContextMixin<WithFinalizationRegistryMixin> {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_finalization_registry_mixin(this: *mut Self) {
        WithFinalizationRegistryMixin::construct(this as *mut WithFinalizationRegistryMixin);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_finalization_registry_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithFinalizationRegistryMixin::destroy(this as *mut WithFinalizationRegistryMixin);
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithHeapInternalsWithCppHeapWithCustomSpace::construct(
            this as *mut WithHeapInternalsWithCppHeapWithCustomSpace,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsWithCppHeapWithCustomSpace::destroy(this as *mut WithHeapInternalsWithCppHeapWithCustomSpace);
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn construct_test_with_heap_internals(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_heap_internals(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals);
    }

    #[inline]
    pub unsafe fn context_test_with_heap_internals(this: *const Self) -> Local<Context> {
        Self::v8_context_test_with_heap_internals(this)
    }

    #[inline]
    pub unsafe fn v8_context_test_with_heap_internals(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_global_property_test_with_heap_internals(this: *mut Self, name: *const i8, value: Local<Value>) {
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(
                    &Self::v8_context_test_with_heap_internals(this)
                ))),
                Self::v8_context_test_with_heap_internals(this),
                Local::<Value>::from_local(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::new_string(
                    this as *mut WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                    name
                )),
                value
            )),
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

impl WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>> {
    #[inline]
    pub unsafe fn construct_with_default_platform_mixin_with_stress_compaction(this: *mut Self) {
        WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::construct(
            this as *mut WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_with_default_platform_mixin_with_stress_compaction(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::destroy(
            this as *mut WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>,
        );
    }
}

impl WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>> {
    #[inline]
    pub unsafe fn construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::construct(
            this as *mut WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        Context::exit(
            Local::<Context>::arrow(
                &PersistentBase::<Context>::get(
                    &raw const (*this).context.base,
                    WithIsolateMixin::<
                        WithCppHeap<WithMemoryReducerMockPlatformMixin>,
                        { CountersMode::NoCounters as u32 },
                    >::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<WithMemoryReducerMockPlatformMixin>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            ),
        );
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::destroy(
            this as *mut WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>,
        );
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::construct(
            this as *mut WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::destroy(
            this as *mut WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap,
        );
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithHeapInternalsWithCppHeapWithCustomSpace_2::construct(
            this as *mut WithHeapInternalsWithCppHeapWithCustomSpace_2,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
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
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsWithCppHeapWithCustomSpace_2::destroy(
            this as *mut WithHeapInternalsWithCppHeapWithCustomSpace_2,
        );
    }
}

impl WithContextMixin<TestWithIsolateAndZone> {
    #[inline]
    pub unsafe fn construct_test_with_isolate_and_zone(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE);
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(
            &raw mut (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_and_zone(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE);
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone);
    }
}

impl<TMixin: Copy> WithContextMixin<TMixin> {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { Self::v8_context(this) }

    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_global_property(this: *mut Self, name: *const i8, value: Local<Value>) {
        check!(
            Maybe::<bool>::from_just_move(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&Self::v8_context(this)))),
                Self::v8_context(this),
                Local::<Value>::from_local(TestWithIsolate::new_string(this as *mut TestWithIsolate, name)),
                value
            )),
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithContextMixin<TMixin>),
    pub delete: unsafe fn(*mut WithContextMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithContextMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithContextMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithContextMixin<TMixin>),
    pub setup: unsafe fn(*mut WithContextMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithContextMixinVtable<
            WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    > {
        destroy: WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
        >::destroy_test_with_platform_with_isolate_mixin,
        delete: |p0| unsafe {
            WithContextMixin::<
                WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
            >::destroy_test_with_platform_with_isolate_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestWithContextVtable = WithContextMixinVtable<TestWithIsolate>;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<TestWithContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithContextVtable {
        destroy: TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin,
        delete: |p0| unsafe {
            TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithIsolateScopeMixinCompileType>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixinVtable::<WithIsolateScopeMixinCompileType> {
            destroy: WithContextMixin::<WithIsolateScopeMixinCompileType>::destroy_compile_type,
            delete: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixinCompileType>::destroy_compile_type(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithContextMixin<WithIsolateScopeMixinCompileType>,
            base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixinCompileType>::destroy_compile_type((p0 as *mut u8).sub(
                    offset_of!(
                        WithContextMixin<WithIsolateScopeMixinCompileType>,
                        base.base.base.base.base_with_param_interface
                    ),
                )
                    as *mut WithContextMixin<WithIsolateScopeMixinCompileType>)
            },
            delete: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixinCompileType>::destroy_compile_type((p0 as *mut u8).sub(
                    offset_of!(
                        WithContextMixin<WithIsolateScopeMixinCompileType>,
                        base.base.base.base.base_with_param_interface
                    ),
                )
                    as *mut WithContextMixin<WithIsolateScopeMixinCompileType>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithContextMixin<WithIsolateScopeMixinCompileType>,
                    base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type TestJSSharedMemoryWithContextVtable = WithContextMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithContextVtable {
        destroy: TestJSSharedMemoryWithContext::destroy_test_js_shared_memory_with_platform,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithContext::destroy_test_js_shared_memory_with_platform(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestShadowRealmWithContextVtable = WithContextMixinVtable<
    WithIsolateScopeMixin<
        WithIsolateMixin<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
>;

pub static WITH_CONTEXT_MIXIN_TEST_VTABLE: rt::Const<(rt::VTable<TestShadowRealmWithContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestShadowRealmWithContextVtable {
            destroy: TestShadowRealmWithContext::destroy_test,
            delete: |p0| unsafe {
                TestShadowRealmWithContext::destroy_test(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable<WithFinalizationRegistryMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable::<WithFinalizationRegistryMixin> { destroy: WithContextMixin::<WithFinalizationRegistryMixin>::destroy_test_with_isolate_with_finalization_registry_mixin, delete: |p0| unsafe {
        WithContextMixin::<WithFinalizationRegistryMixin>::destroy_test_with_isolate_with_finalization_registry_mixin(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithCustomSpace>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithCustomSpace> { destroy: WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace>::destroy_test_with_platform_with_cpp_heap_with_custom_space, delete: |p0| unsafe {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace>::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type TestWithHeapInternalsAndContextVtable = WithContextMixinVtable<TestWithHeapInternals>;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapInternalsAndContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapInternalsAndContextVtable {
        destroy: TestWithHeapInternalsAndContext::destroy_test_with_heap_internals,
        delete: |p0| unsafe {
            TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable::<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>> { destroy: WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>>::destroy_with_default_platform_mixin_with_stress_compaction, delete: |p0| unsafe {
        WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>>::destroy_with_default_platform_mixin_with_stress_compaction(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            WithContextMixinVtable::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>> {
                destroy: WithContextMixin::<
                    WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>,
                >::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin,
                delete: |p0| unsafe {
                    WithContextMixin::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>::destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
    },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap> { destroy: WithContextMixin::<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap, delete: |p0| unsafe {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithCustomSpace_2>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithCustomSpace_2> { destroy: WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace_2>::destroy_test_with_platform_with_cpp_heap_with_custom_space, delete: |p0| unsafe {
        WithContextMixin::<WithHeapInternalsWithCppHeapWithCustomSpace_2>::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<TestWithIsolateAndZone>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable::<TestWithIsolateAndZone> {
        destroy: WithContextMixin::<TestWithIsolateAndZone>::destroy_test_with_isolate_and_zone,
        delete: |p0| unsafe {
            WithContextMixin::<TestWithIsolateAndZone>::destroy_test_with_isolate_and_zone(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(TestWithContext as Construct: construct(this: *mut Self) = Self::construct_test_with_isolate_with_isolate_scope_mixin);
rt::forward!(TestWithContext as Destroy: destroy(this: *mut Self) = Self::destroy_test_with_isolate_with_isolate_scope_mixin);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

impl PrintExtension {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const PrintExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

rt::forward!(PrintExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub static PRINT_EXTENSION_NAME: rt::Const<*const i8> = rt::Const::new(c"v8/print".as_ptr());

impl PrintExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            *PRINT_EXTENSION_NAME.p(),
            c"native function print();".as_ptr(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = rt::table!(PRINT_EXTENSION_VTABLE);
    }

    #[inline]
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<v8_primitive::String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn print(info: *const FunctionCallbackInfo<Value>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::length(info) {
            {
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::get_isolate(info)));
                rt::object!(
                    str_ = Utf8Value::construct(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                        FunctionCallbackInfo::<Value>::index(info, i)
                    )
                );
                if Utf8Value::deref_mut(str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(Utf8Value::deref_mut(str_)));
            }
            i += 1;
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtensionVtable {
    pub destroy: unsafe fn(*mut PrintExtension),
    pub delete: unsafe fn(*mut PrintExtension),
    pub get_native_function_template: unsafe fn(*mut PrintExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static PRINT_EXTENSION_VTABLE: rt::Const<(rt::VTable<PrintExtensionVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrintExtensionVtable {
        destroy: PrintExtension::destroy,
        delete: |p0| unsafe {
            PrintExtension::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            PrintExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
        },
    },
},));

rt::forward!(PrintExtension as lazy_instance::Construct: construct(this: *mut Self) = Self::construct);

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: *mut ScriptStreamingTask,
}

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: *mut ScriptStreamingTask) {
        rt::object!(thread = Self::construct(task));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        Thread::join(thread as *mut Thread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, task: *mut ScriptStreamingTask) {
        Thread::construct(this as *mut Thread, &ThreadOptions::new());
        (*this).base.vptr = rt::table!(STREAMER_THREAD_VTABLE);
        (*this).task = task;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) { ScriptStreamingTask::run((*this).task); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThreadVtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub run: unsafe fn(*mut StreamerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut StreamerThread),
    pub dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThreadVtable {
        destroy: StreamerThread::destroy,
        delete: |p0| unsafe {
            StreamerThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: StreamerThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

#[inline]
pub unsafe fn try_run_js(isolate: *mut Isolate, context: Local<Context>, source: *const i8) -> MaybeLocal<Value> {
    TestWithIsolate::try_run_js_isolate_context(isolate, context, source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: *const i8,
}

impl StaticOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data };
        this.base.base.vptr = rt::table!(STATIC_ONE_BYTE_RESOURCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ExternalOneByteStringResource::destroy(this as *mut ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { rt::strlen((*this).data) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOneByteResourceVtable {
    pub destroy: unsafe fn(*mut StaticOneByteResource),
    pub delete: unsafe fn(*mut StaticOneByteResource),
    pub is_cacheable: unsafe fn(*const StaticOneByteResource) -> bool,
    pub unaccount: unsafe fn(*mut StaticOneByteResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const StaticOneByteResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const StaticOneByteResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut StaticOneByteResource),
    pub lock: unsafe fn(*const StaticOneByteResource),
    pub unlock: unsafe fn(*const StaticOneByteResource),
    pub data: unsafe fn(*const StaticOneByteResource) -> *const i8,
    pub length: unsafe fn(*const StaticOneByteResource) -> usize,
}

pub static STATIC_ONE_BYTE_RESOURCE_VTABLE: rt::Const<(rt::VTable<StaticOneByteResourceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StaticOneByteResourceVtable {
            destroy: StaticOneByteResource::destroy,
            delete: |p0| unsafe {
                StaticOneByteResource::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_cacheable: |p0| unsafe {
                ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase)
            },
            unaccount: |p0, p1| unsafe {
                ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1)
            },
            estimate_memory_usage: |p0| unsafe {
                ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
            },
            dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
            lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
            unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
            data: StaticOneByteResource::data,
            length: StaticOneByteResource::length,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin<TMixin> {
    pub base: TMixin,
}

pub type TestWithNativeContextAndCounters = WithInternalIsolateMixin<
    WithContextMixin<
        WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    >,
>;

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin(this: *mut Self) {
        WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
        >::destroy_test_with_platform_with_isolate_mixin(
            this as *mut WithContextMixin<
                WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin(this: *mut Self) {
        WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
        >::construct_test_with_platform_with_isolate_mixin(
            this as *mut WithContextMixin<
                WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE);
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_isolate_mixin(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>,
            >,
        )
    }

    #[inline]
    pub unsafe fn run_js_object(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::EnableCounters as u32 },
        >(this, source))
    }
}

pub type TestWithNativeContext = WithInternalIsolateMixin<TestWithContext>;

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn destroy_test_with_context(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn construct_test_with_context(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE);
    }

    #[inline]
    pub unsafe fn run_js_heap_object(this: *mut Self, source: *const i8) -> Handle<HeapObject> {
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_object(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_regexp(this: *mut Self, source: *const i8) -> Handle<JSRegExp> {
        cast::<Handle<Object>, Handle<JSRegExp>, JSRegExp, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_smi(this: *mut Self, source: *const i8) -> Handle<Smi> {
        cast::<Handle<Object>, Handle<Smi>, Smi, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_string(this: *mut Self, source: *const i8) -> Handle<String> {
        cast::<Handle<Object>, Handle<String>, String, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_external_one_byte_string_resource(
        this: *mut Self,
        source: *mut ExternalOneByteStringResource,
    ) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::from_handle(cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(
            Self::run_js_internal_external_one_byte_string_resource(this, source),
        ))
    }

    #[inline]
    pub unsafe fn run_js_internal_external_one_byte_string_resource(
        this: *mut Self,
        source: *mut ExternalOneByteStringResource,
    ) -> Handle<Object> {
        Utils::open_handle_data(Local::<Value>::deref(&TestWithIsolate::run_js_external_one_byte_string_resource(
            this as *mut TestWithIsolate,
            source,
        )) as *const Data)
    }
}

impl WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>> {
    #[inline]
    pub unsafe fn destroy_compile_type(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixinCompileType>::destroy_compile_type(
            this as *mut WithContextMixin<WithIsolateScopeMixinCompileType>,
        );
    }

    #[inline]
    pub unsafe fn construct_compile_type(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixinCompileType>::construct_compile_type(
            this as *mut WithContextMixin<WithIsolateScopeMixinCompileType>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1);
    }

    #[inline]
    pub unsafe fn isolate_compile_type(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateScopeMixinCompileType::i_isolate(this as *const WithIsolateScopeMixinCompileType)
    }
}

pub type TestJSSharedMemoryWithNativeContext = WithInternalIsolateMixin<TestJSSharedMemoryWithContext>;

impl TestJSSharedMemoryWithNativeContext {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_context(this: *mut Self) {
        TestJSSharedMemoryWithContext::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithContext,
        );
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_context(this: *mut Self) {
        TestJSSharedMemoryWithContext::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE);
    }
}

impl WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>> {
    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_finalization_registry_mixin(this: *mut Self) {
        WithContextMixin::<WithFinalizationRegistryMixin>::destroy_test_with_isolate_with_finalization_registry_mixin(
            this as *mut WithContextMixin<WithFinalizationRegistryMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_isolate_with_finalization_registry_mixin(this: *mut Self) {
        WithContextMixin::<WithFinalizationRegistryMixin>::construct_test_with_isolate_with_finalization_registry_mixin(
            this as *mut WithContextMixin<WithFinalizationRegistryMixin>,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE);
    }

    #[inline]
    pub unsafe fn run_js_js_array(this: *mut Self, source: *const i8) -> Handle<JSArray> {
        cast::<Handle<Object>, Handle<JSArray>, JSArray, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_bound_function(this: *mut Self, source: *const i8) -> Handle<JSBoundFunction> {
        cast::<Handle<Object>, Handle<JSBoundFunction>, JSBoundFunction, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_promise(this: *mut Self, source: *const i8) -> Handle<JSPromise> {
        cast::<Handle<Object>, Handle<JSPromise>, JSPromise, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_proxy(this: *mut Self, source: *const i8) -> Handle<JSProxy> {
        cast::<Handle<Object>, Handle<JSProxy>, JSProxy, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(this: *mut Self, source: *const i8) -> Handle<JSReceiver> {
        cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }
}

pub type InternalTestWithIsolate = WithInternalIsolateMixin<TestWithIsolate>;

impl InternalTestWithIsolate {
    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_isolate_scope_mixin(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }

    #[inline]
    pub unsafe fn construct_test_with_isolate_with_isolate_scope_mixin(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE);
    }
}

pub type TestJSSharedMemoryWithIsolate = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

impl TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::destroy_test_js_shared_memory_with_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::construct_test_js_shared_memory_with_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE);
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >
{
    #[inline]
    pub unsafe fn destroy_shared_heap_empty_test_platform(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::destroy_shared_heap_empty_test_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::construct_shared_heap_empty_test_platform(this as *mut WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE);
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_cpp_heap_with_custom_space(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_cpp_heap_with_custom_space(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>)
    }
}

pub type WithInternalIsolateMixinWithCppHeap = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>,
>;

impl WithInternalIsolateMixinWithCppHeap {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_cpp_heap(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_cpp_heap(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
    }

    #[inline]
    pub unsafe fn factory_test_with_platform(this: *const Self) -> *mut Factory {
        isolate::Isolate::factory(Self::isolate_test_with_platform_with_cpp_heap(this))
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>)
    }

    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::from_handle(isolate::Isolate::native_context(
            Self::isolate_test_with_platform_with_cpp_heap(this),
        ))
    }

    #[inline]
    pub unsafe fn run_js(this: *mut Self, source: *const i8) -> Handle<HeapObject> {
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(Self::run_js_internal::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_function(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Self::run_js_internal::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_object(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Self::run_js_internal::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(this: *mut Self, source: *const i8) -> Handle<JSReceiver> {
        cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(Self::run_js_internal::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_object(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_internal_context(
        this: *mut Self,
        context: Local<Context>,
        source: *const i8,
    ) -> Handle<Object> {
        Utils::open_handle_data(Local::<Value>::deref(&WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::run_js_context(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
            context,
            source,
        )) as *const Data)
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinTest> {
    #[inline]
    pub unsafe fn destroy_test(this: *mut Self) {
        WithIsolateScopeMixinTest::destroy_test_with_small_heap_flags_mixin(this as *mut WithIsolateScopeMixinTest);
    }

    #[inline]
    pub unsafe fn construct_test(this: *mut Self) {
        WithIsolateScopeMixinTest::construct_test_with_small_heap_flags_mixin(this as *mut WithIsolateScopeMixinTest);
        *(this as *mut *const rt::Table) = rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE);
    }
}

pub type WithInternalIsolateMixinWithStressCompaction = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
>;

impl WithInternalIsolateMixinWithStressCompaction {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_stress_compaction(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_stress_compaction(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_stress_compaction(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
    }
}

pub type WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin = WithInternalIsolateMixin<
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
>;

impl WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        )
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(this: *mut Self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        )
    }
}

rt::forward!(TestWithNativeContext as Destroy: destroy(this: *mut Self) = Self::destroy_test_with_context);

impl<TMixin: Copy> WithInternalIsolateMixin<TMixin> {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { isolate::Isolate::factory(Self::isolate(this)) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        TestWithIsolate::i_isolate(this as *const TestWithIsolate)
    }

    #[inline]
    pub unsafe fn run_js_internal<T: Copy, const N: u32>(this: *mut Self, source: *const i8) -> Handle<Object> {
        Utils::open_handle_data(Local::<Value>::deref(&WithIsolateScopeMixin::<WithIsolateMixin<T, N>>::run_js(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<T, N>>,
            source,
        )) as *const Data)
    }

    #[inline]
    pub unsafe fn random_number_generator(this: *const Self) -> *mut RandomNumberGenerator {
        isolate::Isolate::random_number_generator(Self::isolate(this))
    }
}

impl<T: Copy> WithInternalIsolateMixin<WithContextMixin<T>> {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::from_handle(isolate::Isolate::native_context(Self::isolate(this)))
    }

    #[inline]
    pub unsafe fn run_js_js_function(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }
}

impl WithInternalIsolateMixinWithCppHeap {
    #[inline]
    pub unsafe fn run_js_context<T: Copy>(this: *mut Self, context: Local<Context>, source: *const i8) -> Handle<T> {
        cast::<Handle<Object>, Handle<T>, T, Object>(WithInternalIsolateMixinWithCppHeap::run_js_internal_context(
            this, context, source,
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub setup: unsafe fn(*mut WithInternalIsolateMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type TestWithNativeContextAndCountersVtable = WithInternalIsolateMixinVtable<
    WithContextMixin<
        WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    >,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextAndCountersVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContextAndCountersVtable {
        destroy: TestWithNativeContextAndCounters::destroy_test_with_platform_with_isolate_mixin,
        delete: |p0| unsafe {
            TestWithNativeContextAndCounters::destroy_test_with_platform_with_isolate_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestWithNativeContextVtable = WithInternalIsolateMixinVtable<TestWithContext>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE: rt::Const<(rt::VTable<TestWithNativeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContextVtable {
            destroy: TestWithNativeContext::destroy_test_with_context,
            delete: |p0| unsafe {
                TestWithNativeContext::destroy_test_with_context(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtable<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixinVtable::<WithContextMixin<WithIsolateScopeMixinCompileType>> {
            destroy:
                WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy_compile_type,
            delete: |p0| unsafe {
                WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy_compile_type(
                    p0,
                );
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
            base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy_compile_type(
                    (p0 as *mut u8).sub(offset_of!(
                        WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        base.base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                )
            },
            delete: |p0| unsafe {
                WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy_compile_type(
                    (p0 as *mut u8).sub(offset_of!(
                        WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        base.base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                    base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type TestJSSharedMemoryWithNativeContextVtable = WithInternalIsolateMixinVtable<TestJSSharedMemoryWithContext>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithNativeContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithNativeContextVtable {
        destroy: TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithNativeContext::destroy_test_js_shared_memory_with_context(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixinVtable<WithContextMixin<WithFinalizationRegistryMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixinVtable::<WithContextMixin<WithFinalizationRegistryMixin>> { destroy: WithInternalIsolateMixin::<WithContextMixin<WithFinalizationRegistryMixin>>::destroy_test_with_isolate_with_finalization_registry_mixin, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithContextMixin<WithFinalizationRegistryMixin>>::destroy_test_with_isolate_with_finalization_registry_mixin(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type InternalTestWithIsolateVtable = WithInternalIsolateMixinVtable<TestWithIsolate>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<InternalTestWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InternalTestWithIsolateVtable {
        destroy: InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin,
        delete: |p0| unsafe {
            InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestJSSharedMemoryWithIsolateVtable = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithIsolateVtable {
        destroy: TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixinVtable<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >::destroy_shared_heap_empty_test_platform,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
                >,
            >::destroy_shared_heap_empty_test_platform(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixinVtable<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                >,
            >::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithInternalIsolateMixinVtableWithCppHeap = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableWithCppHeap>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtableWithCppHeap {
        destroy: WithInternalIsolateMixinWithCppHeap::destroy_test_with_platform_with_cpp_heap,
        delete: |p0| unsafe {
            WithInternalIsolateMixinWithCppHeap::destroy_test_with_platform_with_cpp_heap(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtable<WithIsolateScopeMixinTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtable::<WithIsolateScopeMixinTest> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinTest>::destroy_test,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixinTest>::destroy_test(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithInternalIsolateMixinVtableWithStressCompaction = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableWithStressCompaction>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtableWithStressCompaction {
        destroy: WithInternalIsolateMixinWithStressCompaction::destroy_test_with_platform_with_stress_compaction,
        delete: |p0| unsafe {
            WithInternalIsolateMixinWithStressCompaction::destroy_test_with_platform_with_stress_compaction(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin { destroy: WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin, delete: |p0| unsafe {
        WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(
        rt::VTable<
            WithInternalIsolateMixinVtable<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixinVtable<
            WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixin<
                    WithIsolateMixin<
                        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                        { CountersMode::NoCounters as u32 },
                    >,
                >,
            >::destroy_test_with_platform_with_cpp_heap_with_custom_space(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(TestWithNativeContext as Construct: construct(this: *mut Self) = Self::construct_test_with_context);

impl<T: Copy> unified_heap_utils::Isolate for WithInternalIsolateMixin<WithContextMixin<T>> {
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<WithContextMixin<T>>::isolate(this)
    }
}

rt::forward!(InternalTestWithIsolate as unified_heap_utils::Isolate: isolate(this: *const Self) -> *mut isolate::Isolate = Self::isolate);
rt::forward!(WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>> as unified_heap_utils::Isolate: isolate(this: *const Self) -> *mut isolate::Isolate = WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>>::isolate_test_with_platform_with_cpp_heap_with_custom_space);
rt::forward!(WithInternalIsolateMixinWithCppHeap as unified_heap_utils::Isolate: isolate(this: *const Self) -> *mut isolate::Isolate = Self::isolate_test_with_platform_with_cpp_heap);
rt::forward!(WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>> as unified_heap_utils::Isolate: isolate(this: *const Self) -> *mut isolate::Isolate = WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>>::isolate_test_with_platform_with_cpp_heap_with_custom_space);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin<TMixin> {
    pub base: TMixin,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

pub type TestWithContextAndZone = WithZoneMixin<TestWithContext>;

impl TestWithContextAndZone {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type TestWithZone = WithZoneMixin<TestWithPlatform>;

impl TestWithZone {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixinValueType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinValueType::destroy(this as *mut WithDefaultPlatformMixinValueType);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinValueType::construct(this as *mut WithDefaultPlatformMixinValueType);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy(
            this as *mut WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::construct(
            this as *mut WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE, 1);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy(
            this as *mut WithDefaultPlatformMixin<TestWithParam<AddressType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam<AddressType>>::construct(
            this as *mut WithDefaultPlatformMixin<TestWithParam<AddressType>>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE);
        (*this).base.base.base_with_param_interface.vptr = rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE, 1);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type TestWithNativeContextAndZone = WithZoneMixin<TestWithNativeContext>;

impl TestWithNativeContextAndZone {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        TestWithNativeContext::destroy_test_with_context(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContext::construct_test_with_context(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy_compile_type(
            this as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::construct_compile_type(
            this as *mut WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE);
        (*this).base.base.base.base.base.base.base_with_param_interface.vptr =
            rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE, 1);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type TestWithIsolateAndZone = WithZoneMixin<InternalTestWithIsolate>;

impl TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        InternalTestWithIsolate::destroy_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(
            this as *mut InternalTestWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE);
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

rt::forward!(TestWithZone as Destroy: destroy(this: *mut Self) = Self::destroy);

impl<TMixin: Copy> WithZoneMixin<TMixin> {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixinVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub delete: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub setup: unsafe fn(*mut WithZoneMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type TestWithContextAndZoneVtable = WithZoneMixinVtable<TestWithContext>;

pub static WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE: rt::Const<(rt::VTable<TestWithContextAndZoneVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithContextAndZoneVtable {
            destroy: TestWithContextAndZone::destroy,
            delete: |p0| unsafe {
                TestWithContextAndZone::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type TestWithZoneVtable = WithZoneMixinVtable<TestWithPlatform>;

pub static WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestWithZoneVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithZoneVtable {
            destroy: TestWithZone::destroy,
            delete: |p0| unsafe {
                TestWithZone::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixinValueType>>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixinValueType> {
            destroy: WithZoneMixin::<WithDefaultPlatformMixinValueType>::destroy,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixinValueType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixinValueType>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixinValueType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithDefaultPlatformMixinValueType>,
                    base.base.base_with_param_interface
                ))
                    as *mut WithZoneMixin<WithDefaultPlatformMixinValueType>)
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixinValueType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithDefaultPlatformMixinValueType>,
                    base.base.base_with_param_interface
                ))
                    as *mut WithZoneMixin<WithDefaultPlatformMixinValueType>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithDefaultPlatformMixinValueType>,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>> {
            destroy:
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>::destroy,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
                        base.base.base_with_param_interface
                    ))
                        as *mut WithZoneMixin<
                            WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                        >,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>::destroy((p0 as *mut u8).sub(offset_of!(WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>, base.base.base_with_param_interface)) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixin<TestWithParam<AddressType>>>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixin<TestWithParam<AddressType>>> {
            destroy: WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>::destroy,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                        base.base.base_with_param_interface
                    ),
                )
                    as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>)
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                        base.base.base_with_param_interface
                    ),
                )
                    as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                    base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type TestWithNativeContextAndZoneVtable = WithZoneMixinVtable<TestWithNativeContext>;

pub static WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextAndZoneVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithNativeContextAndZoneVtable {
        destroy: TestWithNativeContextAndZone::destroy,
        delete: |p0| unsafe {
            TestWithNativeContextAndZone::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtable::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>> {
            destroy:
                WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::destroy,
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::destroy(
                    p0,
                );
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
            base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
                        base.base.base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithZoneMixin<
                            WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        >,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
                        base.base.base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithZoneMixin<
                            WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        >,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
                    base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type TestWithIsolateAndZoneVtable = WithZoneMixinVtable<InternalTestWithIsolate>;

pub static WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(rt::VTable<TestWithIsolateAndZoneVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
            destroy: TestWithIsolateAndZone::destroy,
            delete: |p0| unsafe {
                TestWithIsolateAndZone::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

rt::forward!(TestWithZone as Construct: construct(this: *mut Self) = Self::construct);

/// For GTest.
#[inline]
pub unsafe fn print_to(o: TaggedObject, os: *mut ostream) { ostream::shl_void(os, o.base.ptr() as *mut rt::c_void); }

#[inline]
pub unsafe fn print_to_smi(o: TaggedSmi, os: *mut ostream) { ostream::shl_void(os, o.base.ptr() as *mut rt::c_void); }

#[inline]
pub unsafe fn ascii_to_two_byte_string(source: *const i8) -> *mut u16 {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn ascii_to_two_byte_string_u16(source: *const u16, length_out: *mut usize) -> *mut u16 {
    let array_length = CharTraitsU16::length(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out = array_length.wrapping_sub(1);
    }
    converted
}

#[inline]
pub unsafe fn make_name(isolate: *mut isolate::Isolate, str_: *const i8, suffix: i32) -> DirectHandle<String> {
    TestWithIsolate::make_name_isolate(isolate, str_, suffix)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTransitionsAccessor {
    pub base: TransitionsAccessor,
}

impl TestTransitionsAccessor {
    #[inline]
    pub unsafe fn new(isolate: *mut isolate::Isolate, map: DirectHandle<Map>) -> Self {
        Self { base: TransitionsAccessor::new(isolate, map.deref(), false) }
    }

    /// Expose internals for tests.
    #[inline]
    pub unsafe fn is_uninitialized_encoding(this: *mut Self) -> bool {
        matches!(
            TransitionsAccessor::encoding(this as *mut TransitionsAccessor),
            TransitionsAccessorEncoding::Uninitialized
        )
    }

    #[inline]
    pub unsafe fn is_weak_ref_encoding(this: *mut Self) -> bool {
        matches!(TransitionsAccessor::encoding(this as *mut TransitionsAccessor), TransitionsAccessorEncoding::WeakRef)
    }

    #[inline]
    pub unsafe fn is_full_transition_array_encoding(this: *mut Self) -> bool {
        matches!(
            TransitionsAccessor::encoding(this as *mut TransitionsAccessor),
            TransitionsAccessorEncoding::FullTransitionArray
        )
    }

    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32 { TransitionsAccessor::capacity(this as *mut TransitionsAccessor) }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> Tagged<TransitionArray> {
        TransitionsAccessor::transitions(this as *mut TransitionsAccessor)
    }
}

/// Helper class that allows to write tests in a slot size independent manner.
/// Use helper.slot(X) to get X'th slot identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorHelper {
    pub vector: Handle<FeedbackVector>,
    pub slots: vector<FeedbackSlot, allocator<FeedbackSlot>>,
}

impl FeedbackVectorHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<FeedbackSlot, allocator<FeedbackSlot>>::destroy(&raw mut (*this).slots);
    }

    #[inline]
    pub unsafe fn new(vector: Handle<FeedbackVector>) -> Self {
        let mut this = Self { vector, slots: vector::<FeedbackSlot, allocator<FeedbackSlot>>::new() };
        let slot_count = *SafeHeapObjectSize::value_move(&mut FeedbackVector::length(vector.arrow().arrow()));
        vector::<FeedbackSlot, allocator<FeedbackSlot>>::reserve(&raw mut this.slots, slot_count as usize);
        let no_gc = DisallowGarbageCollection::new();
        let mut iter = FeedbackMetadataIterator::new_tagged(FeedbackVector::metadata(vector.arrow().arrow()), no_gc);
        while FeedbackMetadataIterator::has_next(&raw const iter) {
            let slot = FeedbackMetadataIterator::next(&raw mut iter);
            vector::<FeedbackSlot, allocator<FeedbackSlot>>::push_back_copy(&raw mut this.slots, slot);
        }
        this
    }

    #[inline]
    pub unsafe fn vector(this: *mut Self) -> DirectHandle<FeedbackVector> {
        DirectHandle::<FeedbackVector>::from_handle((*this).vector)
    }

    /// Returns slot identifier by numerical index.
    #[inline]
    pub unsafe fn slot(this: *const Self, index: i32) -> FeedbackSlot {
        *vector::<FeedbackSlot, allocator<FeedbackSlot>>::index(&raw const (*this).slots, index as usize)
    }

    /// Returns the number of slots in the feedback vector.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 {
        vector::<FeedbackSlot, allocator<FeedbackSlot>>::size(&raw const (*this).slots) as i32
    }
}

impl rt::Destroy for FeedbackVectorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackVectorHelper) { FeedbackVectorHelper::destroy(this) }
}

pub unsafe fn new_feedback_vector(
    isolate: *mut isolate::Isolate,
    spec_: *mut FeedbackVectorSpec,
) -> Handle<FeedbackVector> {
    FeedbackVector::new_for_testing(isolate, spec_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeCodeEventLogger {
    pub base: CodeEventLogger,
}

impl FakeCodeEventLogger {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeEventLogger::destroy(this as *mut CodeEventLogger); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(FAKE_CODE_EVENT_LOGGER_VTABLE);
    }

    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
    }

    #[inline]
    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeCodeEventLoggerVtable {
    pub destroy: unsafe fn(*mut FakeCodeEventLogger),
    pub delete: unsafe fn(*mut FakeCodeEventLogger),
    pub code_create_event: unsafe fn(*mut FakeCodeEventLogger, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut FakeCodeEventLogger, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut FakeCodeEventLogger, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut FakeCodeEventLogger, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5:
        unsafe fn(*mut FakeCodeEventLogger, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub getter_callback_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub setter_callback_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub native_context_move_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut FakeCodeEventLogger),
    pub code_disable_opt_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub code_deopt_event: unsafe fn(*mut FakeCodeEventLogger, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut FakeCodeEventLogger, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut FakeCodeEventLogger),
    pub is_listening_to_code_events: unsafe fn(*mut FakeCodeEventLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut FakeCodeEventLogger) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut FakeCodeEventLogger, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut FakeCodeEventLogger, *const WasmCode, *const i8, usize),
}

impl rt::Destroy for FakeCodeEventLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeCodeEventLogger) { FakeCodeEventLogger::destroy(this) }
}

pub static FAKE_CODE_EVENT_LOGGER_VTABLE: rt::Const<(rt::VTable<FakeCodeEventLoggerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FakeCodeEventLoggerVtable {
            destroy: FakeCodeEventLogger::destroy,
            delete: |p0| unsafe {
                FakeCodeEventLogger::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::code_create_event(
                    p0 as *mut CodeEventLogger,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::code_create_event_name(
                    p0 as *mut CodeEventLogger,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                CodeEventLogger::code_create_event_shared_function_info(
                    p0 as *mut CodeEventLogger,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CodeEventLogger::code_create_event_shared_function_info_with_line(
                    p0 as *mut CodeEventLogger,
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CodeEventLogger::code_create_event_wasm_code(
                    p0 as *mut CodeEventLogger,
                    CodeTag::from_raw(p1),
                    p2,
                    p3,
                    p4,
                    p5,
                    p6,
                )
            },
            callback_event: |p0, p1, p2| unsafe {
                CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            getter_callback_event: |p0, p1, p2| unsafe {
                CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            setter_callback_event: |p0, p1, p2| unsafe {
                CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::regexp_code_create_event(
                    p0 as *mut CodeEventLogger,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_move_event: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            bytecode_move_event: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: |p0, p1, p2| unsafe {
                CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
            },
            native_context_move_event: |p0, p1, p2| unsafe {
                CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
            },
            code_moving_gc_event: |p0| unsafe { CodeEventLogger::code_moving_gc_event(p0 as *mut CodeEventLogger) },
            code_disable_opt_event: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                CodeEventLogger::code_deopt_event(
                    p0 as *mut CodeEventLogger,
                    rt::same_bytes(p1),
                    DeoptimizeKind::from_raw(p2),
                    p3,
                    p4,
                )
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::code_dependency_change_event(
                    p0 as *mut CodeEventLogger,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
            is_listening_to_code_events: |p0| unsafe {
                CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
            },
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
            log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
                FakeCodeEventLogger::log_recorded_buffer_abstract_code(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
            log_recorded_buffer_2: FakeCodeEventLogger::log_recorded_buffer,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashKeyStore {
    pub mutex: Mutex,
    pub entries: UnorderedMapCrashKeyStoreEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashKeyStoreEntry {
    pub size: CrashKeySize,
    pub value: string,
}

impl CrashKeyStore {
    #[inline]
    pub unsafe fn value_for_key(ret: *mut string, this: *const Self, name: *const string) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        let it = UnorderedMapCrashKeyStoreEntry::find(&raw const (*this).entries, name);
        check!(
            !eq_hash_const_iterator::<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>(
                it,
                UnorderedMapCrashKeyStoreEntry::end(&raw const (*this).entries)
            ),
            c"it != entries_.end()"
        );
        check_not_null!((*it.arrow()).second.get(), c"(it->second.get()) != nullptr");
        *ret = string::new_copy(&raw const (*(*it.arrow()).second.arrow()).value);
    }

    #[inline]
    pub unsafe fn has_key(this: *const Self, name: *const string) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        !eq_hash_const_iterator::<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>(
            UnorderedMapCrashKeyStoreEntry::find(&raw const (*this).entries, name),
            UnorderedMapCrashKeyStoreEntry::end(&raw const (*this).entries),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        UnorderedMapCrashKeyStoreEntry::size(&raw const (*this).entries)
    }
}

impl CrashKeyStoreEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { size: CrashKeySize::Size32, value: string::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).value); }
}

impl CrashKeyStore {
    pub unsafe fn allocate_callback_plain(p0: *const i8, p1: i32) -> *mut rt::c_void {
        Self::allocate_callback(p0, CrashKeySize::from_raw(p1))
    }
}

impl rt::Destroy for CrashKeyStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashKeyStore) { CrashKeyStore::destroy(this) }
}

rt::forward!(CrashKeyStoreEntry as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

/// counter_lookup_callback doesn't pass through any state information about
/// the current Isolate, so we have to store the current counter map somewhere.
/// Fortunately tests run serially, so we can just store it in a static global.
pub static CURRENT_COUNTER_MAP: rt::Global<*mut MapI32String> = rt::Global::new(std::ptr::null_mut::<MapI32String>());

pub static CPP_HEAP: rt::Global<unique_ptr<CppHeap, default_delete<CppHeap>>> = rt::Global::zeroed();

pub unsafe fn start_cpp_heap() {
    rt::at_exit!(CPP_HEAP.p());
}

impl IsolateWrapper {
    /// `use_statically_set_cpp_heap` exists to avoid TSAN issues, see the comment
    /// on `cpp_heap`.
    pub unsafe fn construct(this: *mut Self, counters_mode: CountersMode, use_statically_set_cpp_heap: bool) {
        (*this).array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(
                ArrayBufferAllocator::new_default_allocator(),
            );
        (*this).counter_map = unique_ptr::<MapI32String, default_delete<MapI32String>>::new();
        check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator.get();
        if use_statically_set_cpp_heap {
            (*create_params).cpp_heap = unique_ptr::<CppHeap, default_delete<CppHeap>>::release(CPP_HEAP.p());
        }
        if matches!(counters_mode, CountersMode::EnableCounters) {
            unique_ptr::<MapI32String, default_delete<MapI32String>>::assign_move_string(
                &raw mut (*this).counter_map,
                &mut rt::scoped(make_unique_2::<MapI32String>()).0,
            );
            *CURRENT_COUNTER_MAP.p() = (*this).counter_map.get();
            (*create_params).counter_lookup_callback = Some(|name: *const i8| -> *mut i32 {
                check_not_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) != nullptr");
                // If the name doesn't exist in the counter map, operator[] will default
                // initialize it to zero.
                MapI32String::index_i32(
                    *CURRENT_COUNTER_MAP.p(),
                    &mut rt::scoped(string::with_s(name, rt::zeroed!(allocator<i8>))).0,
                )
            });
        } else {
            (*create_params).counter_lookup_callback =
                Some(|name: *const i8| -> *mut i32 { std::ptr::null_mut::<i32>() });
        }
        (*this).isolate = Isolate::make(create_params);
        check_not_null!(Self::isolate(this), c"(isolate()) != nullptr");
    }

    pub unsafe fn destroy(this: *mut Self) {
        let platform = V8::get_current_platform();
        check_not_null!(platform, c"(platform) != nullptr");
        Isolate::enter((*this).isolate);
        while pump_message_loop(platform, Self::isolate(this), MessageLoopBehavior::DoNotWait) {}
        Isolate::exit((*this).isolate);
        Isolate::dispose((*this).isolate);
        if (*this).counter_map.to_bool() {
            let _cmp = cmp_eq_impl_ptr::<MapI32String>(*CURRENT_COUNTER_MAP.p(), (*this).counter_map.get());
            rt::check!(_cmp, v8_fatal, c"kCurrentCounterMap == counter_map_.get()");
            *CURRENT_COUNTER_MAP.p() = std::ptr::null_mut::<MapI32String>();
        } else {
            check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        }
        unique_ptr::<MapI32String, default_delete<MapI32String>>::destroy_string(&raw mut (*this).counter_map);
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).array_buffer_allocator,
        );
    }
}

rt::forward!(IsolateWrapper as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub static G_CURRENT_CRASH_KEY_STORE: rt::Global<*mut CrashKeyStore> =
    rt::Global::new(std::ptr::null_mut::<CrashKeyStore>());

impl CrashKeyStore {
    pub unsafe fn construct(this: *mut Self) {
        Mutex::construct(&raw mut (*this).mutex);
        (*this).entries = UnorderedMapCrashKeyStoreEntry::new();
        check_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) == nullptr");
        *G_CURRENT_CRASH_KEY_STORE.p() = this;
        v8_initialization::V8::set_crash_key_callbacks(Some(Self::allocate_callback_plain), Some(Self::set_callback));
    }

    pub unsafe fn destroy(this: *mut Self) {
        let _cmp = cmp_eq_impl_ptr::<Self>(this, *G_CURRENT_CRASH_KEY_STORE.p());
        rt::check!(_cmp, v8_fatal, c"this == g_current_crash_key_store");
        v8_initialization::V8::set_crash_key_callbacks(None, None);
        *G_CURRENT_CRASH_KEY_STORE.p() = std::ptr::null_mut::<Self>();
        UnorderedMapCrashKeyStoreEntry::destroy_8(&raw mut (*this).entries);
        Mutex::destroy(&raw mut (*this).mutex);
    }

    pub unsafe fn allocate_callback(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        check_not_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) != nullptr");
        Self::allocate_key(*G_CURRENT_CRASH_KEY_STORE.p(), key, size)
    }

    pub unsafe fn set_callback(crash_key: *mut rt::c_void, value: string_view) {
        check_not_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) != nullptr");
        Self::set_value(*G_CURRENT_CRASH_KEY_STORE.p(), crash_key, value);
    }

    pub unsafe fn key_names(ret: *mut UnorderedSetString, this: *const Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        *ret = UnorderedSetString::new();
        let _names = rt::guard(ret);
        UnorderedSetString::reserve(ret, UnorderedMapCrashKeyStoreEntry::size(&raw const (*this).entries));
        let mut begin = UnorderedMapCrashKeyStoreEntry::begin(&raw const (*this).entries);
        let end = UnorderedMapCrashKeyStoreEntry::end(&raw const (*this).entries);
        while !eq_hash_const_iterator::<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>(
            begin, end,
        ) {
            let parts = begin.deref();
            let name = &raw const (*parts).first;
            UnorderedSetString::insert_copy_2(ret, name);
            __hash_map_const_iterator::<
                __hash_const_iterator<
                    *mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>,
                >,
            >::inc(&raw mut begin);
        }
        core::mem::forget(_names);
    }

    pub unsafe fn allocate_key(this: *mut Self, mut key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let PairStringHashValueTypeHashMapIteratorBool { first: it, second: inserted } =
            UnorderedMapCrashKeyStoreEntry::emplace_mutrtcvoid(
                &raw mut (*this).entries,
                &raw mut key,
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        if inserted
            || eq_unique_ptr::<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>(
                (*it.arrow()).second,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            unique_ptr::<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>::assign_move_unique_ptr(
                &raw mut (*it.arrow()).second,
                &mut rt::scoped(make_unique::<
                    CrashKeyStoreEntry,
                    unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>,
                >(CrashKeyStoreEntry::new()))
                .0,
            );
        }
        let entry_ptr = (*it.arrow()).second.get();
        (*entry_ptr).size = size;
        string::clear(&raw mut (*entry_ptr).value);
        entry_ptr as *mut rt::c_void
    }

    pub unsafe fn set_value(this: *mut Self, crash_key: *mut rt::c_void, value: string_view) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let entry = crash_key as *mut CrashKeyStoreEntry;
        let mut found = false;
        let mut begin = UnorderedMapCrashKeyStoreEntry::begin_mut(&raw mut (*this).entries);
        let end = UnorderedMapCrashKeyStoreEntry::end_mut(&raw mut (*this).entries);
        while !eq::<string, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>(begin, end) {
            let parts = begin.deref() as *const PairStringBasicStringCrashKeyStoreEntry;
            let entry_holder = &raw const (*parts).second;
            if (*entry_holder).get() == entry {
                found = true;
                break;
            }
            __hash_map_iterator::<
                __hash_iterator<
                    *mut __hash_node<HashValueTypeCrashKeyStoreEntry, PairStringBasicStringCrashKeyStoreEntry>,
                >,
            >::inc(&raw mut begin);
        }
        check!(found, c"found");
        string::assign_str_wrap_iter::<i8>(&raw mut (*entry).value, value.begin(), value.end());
    }
}
