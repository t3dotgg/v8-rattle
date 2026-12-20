// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-utils.cc, test/unittests/test-utils.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{Construct_2, Destroy, Destroy_2};
use crate::experimental::redline::base::json_parser::Construct;
use crate::imports::strcmp;
use crate::include::{v8_initialization, v8_isolate, v8_object, v8_primitive};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{CrashKeySize, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{DataV2, FunctionCallbackInfo};
use crate::include::v8_isolate::{CreateParams, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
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
use crate::lib::hash_table::{HashConstIteratorString_3, HashIteratorString_8};
use crate::lib::map::MapI32String;
use crate::lib::memory::{
    UniquePtrArrayBufferAllocator, UniquePtrCppHeap, UniquePtrCrashKeyStoreEntry, UniquePtrPlatform,
    UniquePtrStringMap, UniquePtrTracingController, allocator, default_delete, eq_unique_ptr, make_unique_2,
    make_unique_3,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, CharTraitsU16, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleBoolValueType, TupleSharedFlagStrongAliasValueType};
use crate::lib::unordered_map::{
    UnorderedMapCrashKeyStoreEntry, __hash_map_const_iterator, __hash_map_iterator, eq, eq_hash_const_iterator,
};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{
    PairStringBasicStringConstCrashKeyStoreEntry, PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_4,
};
use crate::lib::vector::VectorFeedbackSlot;
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_not_null, check_null, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::ConstVector;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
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
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::utils::allocation::new_array;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::api::interceptor_unittest::InterceptorData;
use crate::test_::unittests::copies::experimental::fuzztests::modules_fuzztest::WithModuleFeatureFlagsMixin;
use crate::test_::unittests::execution::microtask_queue_unittest::WithFinalizationRegistryMixin;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap, WithCppHeapWithCustomSpace,
};
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction;
use crate::test_::unittests::heap::heap_utils::{
    WithCppHeapVtable,
    WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    WithHeapInternalsVtable,
};
use crate::test_::unittests::heap::memory_measurement_unittest::WithMockPlatformMixin;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin;
use crate::test_::unittests::heap::shared_heap_unittest::WithEmptySharedHeapFlagsMixin;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin;
use crate::test_::unittests::libplatform::single_threaded_default_platform_unittest::WithSingleThreadedDefaultPlatformMixin;
use crate::test_::unittests::wasm::{streaming_compilation_unittest, wasm_metrics_unittest};
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, TestWithParam, WithParamInterface,
};
use rt::offset_of;

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_CONFIG_TAG: u16 = 14;

const _: () = assert!((TEST_CONFIG_TAG as i32) < 40);

/// Used for wrapping passing raw pointers to Api callbacks.
pub unsafe fn make_data(isolate: *mut v8_isolate::Isolate, pointer: *mut rt::c_void) -> Local<External> {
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
pub struct WithDefaultPlatformMixinVtable<TMixin> {
    pub base: TMixin,
    pub platform: UniquePtrPlatform,
}

impl WithDefaultPlatformMixinVtable<Test> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
        (*this).base.vptr = &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn platform(this: *const Self) -> *mut Platform { (*this).platform.get() }
}

impl WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<TupleBoolValueType>::construct(this as *mut TestWithParam<TupleBoolValueType>);
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.1.slots as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<TupleBoolValueType>::destroy(this as *mut TestWithParam<TupleBoolValueType>);
    }
}

impl WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<TupleSharedFlagStrongAliasValueType>::construct(
            this as *mut TestWithParam<TupleSharedFlagStrongAliasValueType>,
        );
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.1.slots as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<TupleSharedFlagStrongAliasValueType>::destroy(
            this as *mut TestWithParam<TupleSharedFlagStrongAliasValueType>,
        );
    }
}

impl WithDefaultPlatformMixinVtable<TestWithParam<AddressType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<AddressType>::construct(this as *mut TestWithParam<AddressType>);
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE.0.1.slots as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<AddressType>::destroy(this as *mut TestWithParam<AddressType>);
    }
}

impl WithDefaultPlatformMixinVtable<TestWithParam<CompileType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithParam::<CompileType>::construct(this as *mut TestWithParam<CompileType>);
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
        (*this).base.base_test.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        TestWithParam::<CompileType>::destroy(this as *mut TestWithParam<CompileType>);
    }
}

impl WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithModuleFeatureFlagsMixin::construct(this as *mut WithModuleFeatureFlagsMixin);
        (*this).base.base.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithModuleFeatureFlagsMixin::destroy(this as *mut WithModuleFeatureFlagsMixin);
    }
}

impl WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithJSSharedMemoryFeatureFlagsMixin::construct(this as *mut WithJSSharedMemoryFeatureFlagsMixin);
        (*this).base.base.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithJSSharedMemoryFeatureFlagsMixin::destroy(this as *mut WithJSSharedMemoryFeatureFlagsMixin);
    }
}

impl WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithShadowRealmFeatureFlagsMixin::construct(this as *mut WithShadowRealmFeatureFlagsMixin);
        (*this).base.base.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithShadowRealmFeatureFlagsMixin::destroy(this as *mut WithShadowRealmFeatureFlagsMixin);
    }
}

impl WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithSmallHeapFlagsMixin::construct(this as *mut WithSmallHeapFlagsMixin);
        (*this).base.base.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithSmallHeapFlagsMixin::destroy(this as *mut WithSmallHeapFlagsMixin);
    }
}

impl WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithEmptySharedHeapFlagsMixin::construct(this as *mut WithEmptySharedHeapFlagsMixin);
        (*this).base.base.vptr =
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).platform = UniquePtrPlatform::new();
        UniquePtrPlatform::assign_move::<(), ()>(
            &raw mut (*this).platform,
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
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
            &raw const WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        check_not_null!((*this).platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        UniquePtrPlatform::destroy::<(), (), ()>(&raw mut (*this).platform);
        WithEmptySharedHeapFlagsMixin::destroy(this as *mut WithEmptySharedHeapFlagsMixin);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixinVtable_2<TMixin> {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>),
    pub setup: unsafe fn(*mut WithDefaultPlatformMixinVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE: rt::Const<(rt::VTable<WithDefaultPlatformMixinVtable_2<Test>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2::<Test> {
            destroy: WithDefaultPlatformMixinVtable::<Test>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<Test>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<TestWithParam<TupleBoolValueType>>>,
    rt::VTable<WithParamInterface<TupleBoolValueType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2::<TestWithParam<TupleBoolValueType>> {
            destroy: WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::destroy(p0);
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
            WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleBoolValueType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
                        base.base_with_param_interface
                    ),
                )
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::destroy((p0 as *mut u8).sub(
                    offset_of!(
                        WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
                        base.base_with_param_interface
                    ),
                )
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<TestWithParam<TupleSharedFlagStrongAliasValueType>>>,
    rt::VTable<WithParamInterface<TupleSharedFlagStrongAliasValueType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2::<TestWithParam<TupleSharedFlagStrongAliasValueType>> {
            destroy: WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::destroy(p0);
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
            WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleSharedFlagStrongAliasValueType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
                        base.base_with_param_interface
                    ))
                        as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
                        base.base_with_param_interface
                    ))
                        as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<TestWithParam<AddressType>>>,
    rt::VTable<WithParamInterface<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2::<TestWithParam<AddressType>> {
            destroy: WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::destroy(p0);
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
            WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<AddressType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<TestWithParam<CompileType>>>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2::<TestWithParam<CompileType>> {
            destroy: WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::destroy,
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::destroy(p0);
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
            WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                ))
                    as *mut WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
                    base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<WithModuleFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable_2::<WithModuleFeatureFlagsMixin> {
        destroy: WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<WithJSSharedMemoryFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable_2::<WithJSSharedMemoryFeatureFlagsMixin> {
        destroy: WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<WithShadowRealmFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable_2::<WithShadowRealmFeatureFlagsMixin> {
        destroy: WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<WithSmallHeapFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable_2::<WithSmallHeapFlagsMixin> {
        destroy: WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2<WithEmptySharedHeapFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixinVtable_2::<WithEmptySharedHeapFlagsMixin> {
        destroy: WithDefaultPlatformMixinVtable::<WithEmptySharedHeapFlagsMixin>::destroy,
        delete: |p0| unsafe {
            WithDefaultPlatformMixinVtable::<WithEmptySharedHeapFlagsMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Destroy_2 for WithDefaultPlatformMixinVtable<Test> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WithDefaultPlatformMixinVtable::<Test>::destroy(this) }
}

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
        (*this).base.vptr = &raw const WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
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
        (*this).base.vptr = &raw const WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE.0.0.slots as *const rt::Table;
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
    pub array_buffer_allocator: UniquePtrArrayBufferAllocator,
    pub counter_map: UniquePtrStringMap,
    pub isolate: *mut v8_isolate::Isolate,
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut v8_isolate::Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut isolate::Isolate { (*this).isolate as *mut isolate::Isolate }

    #[inline]
    pub unsafe fn set_cpp_heap_for_next_isolate(mut cpp_heap: UniquePtrCppHeap) {
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        UniquePtrCppHeap::assign_move::<(), ()>(CPP_HEAP.p(), &raw mut cpp_heap);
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
    pub unsafe fn v8_isolate(this: *const Self) -> *mut v8_isolate::Isolate {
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
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin<TMixin, const COUNTERS_MODE: u32> {
    pub base: TMixin,
    pub isolate_wrapper: IsolateWrapper,
}

pub type WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters =
    WithIsolateMixin<WithDefaultPlatformMixinVtable<Test>, { CountersMode::EnableCounters as u32 }>;

impl WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::EnableCounters, true);
    }
}

pub type WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters =
    WithIsolateMixin<WithDefaultPlatformMixinVtable<Test>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinCompileType =
    WithIsolateMixin<WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinCompileType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>>::construct(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin =
    WithIsolateMixin<WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestJSSharedMemoryWithPlatform = WithIsolateMixin<
    WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

impl WithIsolateMixinTestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithJSSharedMemoryFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin = WithIsolateMixin<
    WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

impl WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinSharedHeapEmptyTestPlatform = WithIsolateMixin<
    WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

impl WithIsolateMixinSharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithDefaultPlatformMixinVtable::<WithEmptySharedHeapFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithEmptySharedHeapFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WITH_ISOLATE_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithSingleThreadedDefaultPlatformMixin::destroy(this as *mut WithSingleThreadedDefaultPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithSingleThreadedDefaultPlatformMixin::construct(this as *mut WithSingleThreadedDefaultPlatformMixin);
        (*this).base.base.vptr = &raw const WITH_ISOLATE_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapWithCustomSpace::destroy(this as *mut WithCppHeapWithCustomSpace);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapWithCustomSpace::construct(this as *mut WithCppHeapWithCustomSpace);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithMockPlatformMixin::destroy(this as *mut WithMockPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithMockPlatformMixin::construct(this as *mut WithMockPlatformMixin);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithPlatformWithCppHeap =
    WithIsolateMixin<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinTestWithPlatformWithCppHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapVtable::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap = WithIsolateMixin<
    WithCppHeapVtable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
    { CountersMode::NoCounters as u32 },
>;

impl WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapVtable::<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>::destroy(
            this as *mut WithCppHeapVtable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapVtable::<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>::construct(
            this as *mut WithCppHeapVtable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap =
    WithIsolateMixin<WithCppHeapVtable<WithStressCompaction>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapVtable::<WithStressCompaction>::destroy(this as *mut WithCppHeapVtable<WithStressCompaction>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapVtable::<WithStressCompaction>::construct(this as *mut WithCppHeapVtable<WithStressCompaction>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap =
    WithIsolateMixin<WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>;

impl WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin>::destroy(
            this as *mut WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin>::construct(
            this as *mut WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithCppHeapWithAllocationBeforeConfigureHeap::destroy(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithCppHeapWithAllocationBeforeConfigureHeap::construct(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::destroy(
            this as *mut unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::construct(
            this as *mut unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        wasm_metrics_unittest::WithMockPlatformMixin::destroy(
            this as *mut wasm_metrics_unittest::WithMockPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        wasm_metrics_unittest::WithMockPlatformMixin::construct(
            this as *mut wasm_metrics_unittest::WithMockPlatformMixin,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        streaming_compilation_unittest::WithMockPlatformMixin::destroy(
            this as *mut streaming_compilation_unittest::WithMockPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        streaming_compilation_unittest::WithMockPlatformMixin::construct(
            this as *mut streaming_compilation_unittest::WithMockPlatformMixin,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

pub type WithIsolateMixinWasmUninitializedTestBase = WithIsolateMixin<
    WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
    { CountersMode::NoCounters as u32 },
>;

impl WithIsolateMixinWasmUninitializedTestBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::destroy(&raw mut (*this).isolate_wrapper);
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::construct(&raw mut (*this).isolate_wrapper, CountersMode::NoCounters, true);
    }
}

impl<TMixin: Copy, const COUNTERS_MODE: u32> WithIsolateMixin<TMixin, COUNTERS_MODE> {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut v8_isolate::Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_2<TMixin, const COUNTERS_MODE: u32> {
    pub destroy: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub delete: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub set_up: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub tear_down: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub test_body: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>),
    pub setup: unsafe fn(*mut WithIsolateMixin<TMixin, COUNTERS_MODE>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinEnableCounters =
    WithIsolateMixin_2<WithDefaultPlatformMixinVtable<Test>, { CountersMode::EnableCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinEnableCounters {
        destroy: WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinNoCounters =
    WithIsolateMixin_2<WithDefaultPlatformMixinVtable<Test>, { CountersMode::NoCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinNoCounters>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithPlatformWithDefaultPlatformMixinNoCounters {
        destroy: WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableCompileType =
    WithIsolateMixin_2<WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableCompileType>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixinVtableCompileType {
            destroy: WithIsolateMixinCompileType::destroy,
            delete: |p0| unsafe {
                WithIsolateMixinCompileType::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithIsolateMixinCompileType, base.base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateMixinCompileType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithIsolateMixinCompileType, base.base.base_with_param_interface))
                        as *mut WithIsolateMixinCompileType,
                )
            },
            delete: |p0| unsafe {
                WithIsolateMixinCompileType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithIsolateMixinCompileType, base.base.base_with_param_interface))
                        as *mut WithIsolateMixinCompileType,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(WithIsolateMixinCompileType, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type WithIsolateMixinVtableTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin = WithIsolateMixin_2<
    WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin {
        destroy: WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestJSSharedMemoryWithPlatform = WithIsolateMixin_2<
    WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestJSSharedMemoryWithPlatform>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestJSSharedMemoryWithPlatform {
        destroy: WithIsolateMixinTestJSSharedMemoryWithPlatform::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestJSSharedMemoryWithPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin = WithIsolateMixin_2<
    WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<
    (rt::VTable<WithIsolateMixinVtableTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin {
        destroy: WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableSharedHeapEmptyTestPlatform = WithIsolateMixin_2<
    WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableSharedHeapEmptyTestPlatform>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableSharedHeapEmptyTestPlatform {
        destroy: WithIsolateMixinSharedHeapEmptyTestPlatform::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinSharedHeapEmptyTestPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_2<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_2::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
        destroy:
            WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_2<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_2::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
        destroy: WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_2<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_2::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
        destroy: WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestWithPlatformWithCppHeap =
    WithIsolateMixin_2<WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>, { CountersMode::NoCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestWithPlatformWithCppHeap>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithPlatformWithCppHeap {
        destroy: WithIsolateMixinTestWithPlatformWithCppHeap::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithPlatformWithCppHeap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap = WithIsolateMixin_2<
    WithCppHeapVtable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE:
    rt::Const<(rt::VTable<WithIsolateMixinVtableTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixinVtableTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap {
            destroy: WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::destroy,
            delete: |p0| unsafe {
                WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithIsolateMixinVtableTestWithPlatformWithStressCompactionWithCppHeap =
    WithIsolateMixin_2<WithCppHeapVtable<WithStressCompaction>, { CountersMode::NoCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableTestWithPlatformWithStressCompactionWithCppHeap>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableTestWithPlatformWithStressCompactionWithCppHeap {
        destroy: WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateMixinVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap =
    WithIsolateMixin_2<WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>;

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_VTABLE:
    rt::Const<(rt::VTable<WithIsolateMixinVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixinVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap {
            destroy: WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::destroy,
            delete: |p0| unsafe {
                WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::destroy(p0);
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
            WithIsolateMixin_2<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateMixin_2::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
            destroy: WithIsolateMixin::<
                WithCppHeapWithAllocationBeforeConfigureHeap,
                { CountersMode::NoCounters as u32 },
            >::destroy,
            delete: |p0| unsafe {
                WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::destroy(p0);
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
        WithIsolateMixin_2<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_2::<
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::destroy,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixin_2<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_2::<
        streaming_compilation_unittest::WithMockPlatformMixin,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: WithIsolateMixin::<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >::destroy,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                streaming_compilation_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >::destroy(p0);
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

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_2<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateMixin_2::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
            destroy: WithIsolateMixin::<
                wasm_metrics_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >::destroy,
            delete: |p0| unsafe {
                WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(p0);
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

pub type WithIsolateMixinVtableWasmUninitializedTestBase = WithIsolateMixin_2<
    WithWasmTrapHandlerMixin<WithDefaultPlatformMixinVtable<Test>>,
    { CountersMode::NoCounters as u32 },
>;

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtableWasmUninitializedTestBase>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixinVtableWasmUninitializedTestBase {
        destroy: WithIsolateMixinWasmUninitializedTestBase::destroy,
        delete: |p0| unsafe {
            WithIsolateMixinWasmUninitializedTestBase::destroy(p0);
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
pub struct WithIsolateScopeMixinVtable<TMixin> {
    pub base: TMixin,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::destroy(
            this as *mut WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::construct(
            this as *mut WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            ));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::destroy(
            this as *mut WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::construct(
            this as *mut WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ));
    }

    #[inline]
    pub unsafe fn make_name_isolate(
        isolate: *mut isolate::Isolate,
        str_: *const i8,
        suffix: i32,
    ) -> DirectHandle<String> {
        rt::local!(buffer, array<i8, 128>);
        sn_print_f(<span<i8>>::from_array::<array<i8, 128>, 128>(buffer), c"%s%d".as_ptr(), rt::va!(str_, suffix));
        DirectHandle::from_handle(Self::make_string_isolate(isolate, array::<i8, 128>::data(buffer)))
    }

    #[inline]
    pub unsafe fn make_name(this: *mut Self, str_: *const i8, suffix: i32) -> DirectHandle<String> {
        Self::make_name_isolate(Self::i_isolate(this), str_, suffix)
    }

    #[inline]
    pub unsafe fn make_string_isolate(isolate: *mut isolate::Isolate, str_: *const i8) -> Handle<String> {
        let factory = isolate::Isolate::factory(isolate);
        Factory::internalize_utf8_string(factory, basic_string_view::<i8, CharTraitsI8>::from_s(str_))
    }

    #[inline]
    pub unsafe fn make_string(this: *mut Self, str_: *const i8) -> Handle<String> {
        Self::make_string_isolate(Self::i_isolate(this), str_)
    }

    #[inline]
    pub unsafe fn get_global_isolate(isolate: *mut isolate::Isolate, name: *const i8) -> DirectHandle<JSFunction> {
        let str_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            isolate::Isolate::factory(isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
        ));
        let value = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(isolate::Isolate::global_object(
                    isolate,
                )),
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
        isolate: *mut v8_isolate::Isolate,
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
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                    this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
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
        let isolate = v8_isolate::Isolate::get_current();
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
            v8_isolate::Isolate::get_current_context(isolate),
            &raw mut script_source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
    }

    #[inline]
    pub unsafe fn new_number(this: *mut Self, value: f64) -> Local<Number> {
        Number::make_f64(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            value,
        )
    }

    #[inline]
    pub unsafe fn expect_string(this: *mut Self, code: *const i8, expected: *const i8) {
        let result = Self::run_js(this, code);
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(v8_isolate::Isolate::get_current(), result));
        check_eq!(0, strcmp(expected, Utf8Value::deref(utf8)), c"0 == strcmp(expected, *utf8)");
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinCompileType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_with_param_interface.vptr =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinCompileType::destroy(this as *mut WithIsolateMixinCompileType);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinCompileType::construct(this as *mut WithIsolateMixinCompileType);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_with_param_interface.vptr =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixinCompileType::v8_isolate(this as *const WithIsolateMixinCompileType));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinCompileType::v8_isolate(this as *const WithIsolateMixinCompileType));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::destroy(
            this as *mut WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::construct(
            this as *mut WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            ));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin,
            ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots
                as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestJSSharedMemoryWithPlatform::destroy(
            this as *mut WithIsolateMixinTestJSSharedMemoryWithPlatform,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestJSSharedMemoryWithPlatform::construct(
            this as *mut WithIsolateMixinTestJSSharedMemoryWithPlatform,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
            this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
            this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
        ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::destroy(
            this as *mut WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::construct(
            this as *mut WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            ),
        );
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinSharedHeapEmptyTestPlatform::destroy(this as *mut WithIsolateMixinSharedHeapEmptyTestPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinSharedHeapEmptyTestPlatform::construct(
            this as *mut WithIsolateMixinSharedHeapEmptyTestPlatform,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixinSharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixinSharedHeapEmptyTestPlatform,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixinSharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixinSharedHeapEmptyTestPlatform,
        ));
    }
}

pub type WithIsolateScopeMixinTest = WithIsolateScopeMixinVtable<
    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

impl WithIsolateScopeMixinTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(
            this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::construct(
            this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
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

pub type WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin =
    WithIsolateScopeMixinVtable<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>;

impl WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy(
            this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::construct(
            this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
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

pub type WithIsolateScopeMixinTestWithPlatformWithMockPlatformMixinWithIsolateMixin =
    WithIsolateScopeMixinVtable<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>;

impl WithIsolateScopeMixinTestWithPlatformWithMockPlatformMixinWithIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(
            this as *mut WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct(
            this as *mut WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE
                .0
                .0
                .slots as *const rt::Table;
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

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithPlatformWithCppHeap::destroy(this as *mut WithIsolateMixinTestWithPlatformWithCppHeap);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithPlatformWithCppHeap::construct(
            this as *mut WithIsolateMixinTestWithPlatformWithCppHeap,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
        ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::destroy(
            this as *mut WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::construct(
            this as *mut WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(
            WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
            ),
        );
        (*this).handle_scope = HandleScope::new(
            WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
            ),
        );
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::destroy(
            this as *mut WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::construct(
            this as *mut WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope =
            IsolateScope::new(WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap,
            ));
        (*this).handle_scope =
            HandleScope::new(WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap,
            ));
    }
}

impl WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::destroy(
            this as *mut WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::construct(
            this as *mut WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(
            WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            ),
        );
        (*this).handle_scope = HandleScope::new(
            WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
            ),
        );
    }
}

pub type WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin =
    WithIsolateScopeMixinVtable<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    >;

impl WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::destroy(
            this as *mut WithIsolateMixin<
                WithCppHeapWithAllocationBeforeConfigureHeap,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::construct(this as *mut WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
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

pub type WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2 =
    WithIsolateScopeMixinVtable<
        WithIsolateMixin<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >;

impl WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::destroy(
            this as *mut WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::construct(
            this as *mut WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_2_VTABLE.0.0.slots as *const rt::Table;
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

pub type WithIsolateScopeMixinWasmUninitializedTestBase_2 = WithIsolateScopeMixinVtable<
    WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

pub type WithIsolateScopeMixinWasmUninitializedTestBase = WithIsolateScopeMixinVtable<
    WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

impl WithIsolateScopeMixinWasmUninitializedTestBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(this as *mut WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct(this as *mut WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE.0.0.slots as *const rt::Table;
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

impl WithIsolateScopeMixinWasmUninitializedTestBase_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy(
            this as *mut WithIsolateMixin<
                wasm_metrics_unittest::WithMockPlatformMixin,
                { CountersMode::NoCounters as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct(this as *mut WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE.0.0.slots as *const rt::Table;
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

impl WithIsolateScopeMixinVtable<WithIsolateMixinWasmUninitializedTestBase> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::destroy(&raw mut (*this).handle_scope);
        IsolateScope::destroy(&raw mut (*this).isolate_scope);
        WithIsolateMixinWasmUninitializedTestBase::destroy(this as *mut WithIsolateMixinWasmUninitializedTestBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateMixinWasmUninitializedTestBase::construct(this as *mut WithIsolateMixinWasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope = IsolateScope::new(WithIsolateMixinWasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixinWasmUninitializedTestBase,
        ));
        (*this).handle_scope = HandleScope::new(WithIsolateMixinWasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixinWasmUninitializedTestBase,
        ));
    }
}

impl<T: Copy> WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut v8_isolate::Isolate {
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
            isolate::Isolate::heap(iso),
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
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

impl<T: Copy, const N: u32> WithIsolateScopeMixinVtable<WithIsolateMixin<T, N>> {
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
    pub unsafe fn try_run_js_isolate(
        isolate: *mut v8_isolate::Isolate,
        source: Local<v8_primitive::String>,
    ) -> MaybeLocal<Value> {
        let context = v8_isolate::Isolate::get_current_context(isolate);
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
    WithIsolateScopeMixinVtable<
        WithIsolateMixin<WithDefaultPlatformMixinVtable<T>, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn invoke_major_gc(this: *mut Self, isolate: *mut isolate::Isolate) {
        let iso: *mut isolate::Isolate = if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::collect_garbage(
            isolate::Isolate::heap(iso),
            AllocationSpace::OLD_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixinVtableWithIsolateMixin<TMixin> {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>),
    pub delete: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>),
    pub setup: unsafe fn(*mut WithIsolateScopeMixinVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtableWithIsolateMixin<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithIsolateScopeMixinVtableWithIsolateMixin::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
        > {
            destroy: WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            >::destroy,
            delete: |p0| unsafe {
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWithIsolateMixin::<
        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    > {
        destroy:
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinCompileType>>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinCompileType> {
            destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::destroy,
            delete: |p0| unsafe {
                WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::destroy(p0);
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
            WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
            base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
                    base.base.base.base_with_param_interface
                ))
                    as *mut WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>)
            },
            delete: |p0| unsafe {
                WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
                    base.base.base.base_with_param_interface
                ))
                    as *mut WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
                    base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin> { destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithModuleFeatureFlagsMixinWithDefaultPlatformMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestJSSharedMemoryWithPlatform> {
        destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin> { destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinSharedHeapEmptyTestPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinSharedHeapEmptyTestPlatform> {
        destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithIsolateScopeMixinVtableTest = WithIsolateScopeMixinVtableWithIsolateMixin<
    WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableTest>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixinVtableTest {
            destroy: WithIsolateScopeMixinTest::destroy,
            delete: |p0| unsafe {
                WithIsolateScopeMixinTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin =
    WithIsolateScopeMixinVtableWithIsolateMixin<
        WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
    >;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_VTABLE:
    rt::Const<(rt::VTable<WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin {
            destroy: WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin::destroy,
            delete: |p0| unsafe {
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithIsolateScopeMixinVtableTestWithPlatformWithMockPlatformMixinWithIsolateMixin =
    WithIsolateScopeMixinVtableWithIsolateMixin<
        WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<
    (rt::VTable<WithIsolateScopeMixinVtableTestWithPlatformWithMockPlatformMixinWithIsolateMixin>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableTestWithPlatformWithMockPlatformMixinWithIsolateMixin {
        destroy: WithIsolateScopeMixinTestWithPlatformWithMockPlatformMixinWithIsolateMixin::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinTestWithPlatformWithMockPlatformMixinWithIsolateMixin::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithPlatformWithCppHeap>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithPlatformWithCppHeap> {
        destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap> { destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap> { destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap> { destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin =
    WithIsolateScopeMixinVtableWithIsolateMixin<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    >;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin { destroy: WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin::destroy, delete: |p0| unsafe {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2 =
    WithIsolateScopeMixinVtableWithIsolateMixin<
        WithIsolateMixin<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_2_VTABLE:
    rt::Const<(rt::VTable<WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2 {
            destroy: WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2::destroy,
            delete: |p0| unsafe {
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithIsolateScopeMixinVtableWasmUninitializedTestBase_2 = WithIsolateScopeMixinVtableWithIsolateMixin<
    WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

pub type WithIsolateScopeMixinVtableWasmUninitializedTestBase = WithIsolateScopeMixinVtableWithIsolateMixin<
    WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
>;

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_3_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWasmUninitializedTestBase>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWasmUninitializedTestBase {
        destroy: WithIsolateScopeMixinWasmUninitializedTestBase_2::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinWasmUninitializedTestBase_2::destroy(p0);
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

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_2_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWasmUninitializedTestBase_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWasmUninitializedTestBase_2 {
        destroy: WithIsolateScopeMixinWasmUninitializedTestBase::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinWasmUninitializedTestBase::destroy(p0);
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

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableWithIsolateMixin<WithIsolateMixinWasmUninitializedTestBase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixinVtableWithIsolateMixin::<WithIsolateMixinWasmUninitializedTestBase> {
        destroy: WithIsolateScopeMixinVtable::<WithIsolateMixinWasmUninitializedTestBase>::destroy,
        delete: |p0| unsafe {
            WithIsolateScopeMixinVtable::<WithIsolateMixinWasmUninitializedTestBase>::destroy(p0);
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
pub struct WithContextMixinVtable<TMixin> {
    pub base: TMixin,
    pub context: Global<Context>,
}

pub type WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals =
    WithContextMixinVtable<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>,
        >,
    >;

pub type WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals =
    WithContextMixinVtable<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
            >,
        >,
    >;

pub type WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2 =
    WithContextMixinVtable<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>,
        >,
    >;

impl
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>::construct(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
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
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            >,
        );
    }
}

impl
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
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
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }
}

impl WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_with_param_interface.vptr =
            &raw const WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinCompileType::v8_isolate(this as *const WithIsolateMixinCompileType),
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
            WithIsolateMixinCompileType::v8_isolate(this as *const WithIsolateMixinCompileType),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_with_param_interface.vptr =
            &raw const WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinCompileType::v8_isolate(this as *const WithIsolateMixinCompileType),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
        );
    }
}

impl WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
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
            WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixinTestJSSharedMemoryWithPlatform,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
    }
}

impl
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::construct(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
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
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>::destroy(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>);
    }

    #[inline]
    pub unsafe fn v8_context_test(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin::v8_isolate(
                this as *const WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
            ),
        )
    }
}

impl WithContextMixinVtable<WithFinalizationRegistryMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithFinalizationRegistryMixin::construct(this as *mut WithFinalizationRegistryMixin);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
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
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithFinalizationRegistryMixin::destroy(this as *mut WithFinalizationRegistryMixin);
    }
}

impl WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>::construct(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>::destroy(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>);
    }
}

impl
    WithContextMixinVtable<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    >
{
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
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
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }

    #[inline]
    pub unsafe fn context_test_with_heap_internals(this: *const Self) -> Local<Context> {
        Self::v8_context_test_with_heap_internals(this)
    }

    #[inline]
    pub unsafe fn v8_context_test_with_heap_internals(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithCppHeap::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithCppHeap,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_global_property_test_with_heap_internals(this: *mut Self, name: *const i8, value: Local<Value>) {
        check!(
            Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(
                    &Self::v8_context_test_with_heap_internals(this)
                ))),
                Self::v8_context_test_with_heap_internals(this),
                Local::<Value>::from_local(
                    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::new_string(
                        this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
                        name
                    )
                ),
                value
            )),
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

impl WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

impl WithContextMixinVtable<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::construct(this as *mut WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap::v8_isolate(this as *const WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(this as *mut WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin);
    }
}

impl WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>::construct(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>::destroy(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>);
    }
}

impl WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2 {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>::construct(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>);
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::enter(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, WithIsolateMixin::<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>), &raw const context);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_2_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(&raw const (*this).context.base, WithIsolateMixin::<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(this as *const WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>))));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>::destroy(this as *mut WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>);
    }
}

impl WithContextMixinVtable<WithZoneMixinTestWithIsolate> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE.0.0.slots as *const rt::Table;
        (*this).context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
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
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE.0.0.slots as *const rt::Table;
        Context::exit(Local::<Context>::arrow(&PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        )));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
        Global::<Context>::destroy(&raw mut (*this).context);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

impl<TMixin: Copy> WithContextMixinVtable<TMixin> {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { Self::v8_context(this) }

    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        )
    }

    #[inline]
    pub unsafe fn set_global_property(this: *mut Self, name: *const i8, value: Local<Value>) {
        check!(
            Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
                Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&Self::v8_context(this)))),
                Self::v8_context(this),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    name
                )),
                value
            )),
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixinVtable_2<TMixin> {
    pub destroy: unsafe fn(*mut WithContextMixinVtable<TMixin>),
    pub delete: unsafe fn(*mut WithContextMixinVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithContextMixinVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithContextMixinVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithContextMixinVtable<TMixin>),
    pub setup: unsafe fn(*mut WithContextMixinVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithContextMixinVtable_2<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
    > {
        destroy: WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
        >::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithContextMixinVtable_2<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    > {
        destroy: WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable_2<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixinVtable_2::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>> {
            destroy: WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::destroy,
            delete: |p0| unsafe {
                WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::destroy(p0);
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
            WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
            base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
                        base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
                )
            },
            delete: |p0| unsafe {
                WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::destroy(
                    (p0 as *mut u8).sub(offset_of!(
                        WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
                        base.base.base.base.base_with_param_interface
                    ))
                        as *mut WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
                    base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable_2<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithContextMixinVtable_2::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>> {
            destroy: WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            >::destroy,
            delete: |p0| unsafe {
                WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_CONTEXT_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<
        WithContextMixinVtable_2<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
    > {
        destroy: WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin>,
        >::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithShadowRealmFeatureFlagsMixinWithDefaultPlatformMixin,
                >,
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable_2<WithFinalizationRegistryMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<WithFinalizationRegistryMixin> {
        destroy: WithContextMixinVtable::<WithFinalizationRegistryMixin>::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<WithFinalizationRegistryMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals =
    WithContextMixinVtable_2<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>,
        >,
    >;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals { destroy: WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy, delete: |p0| unsafe {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(
    rt::VTable<
        WithContextMixinVtable_2<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
    > {
        destroy: WithContextMixinVtable::<
            WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin,
        >::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable_2<WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable_2::<WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin> { destroy: WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy, delete: |p0| unsafe {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtable_2<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtable_2::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin> { destroy: WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy, delete: |p0| unsafe {
        WithContextMixinVtable::<WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithContextMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals =
    WithContextMixinVtable_2<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
            >,
        >,
    >;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtableTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals { destroy: WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy, delete: |p0| unsafe {
        WithContextMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2 =
    WithContextMixinVtable_2<
        WithHeapInternalsVtable<
            WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>,
        >,
    >;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_WITH_HEAP_INTERNALS_2_VTABLE: rt::Const<(rt::VTable<WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithContextMixinVtableTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2 { destroy: WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2::destroy, delete: |p0| unsafe {
        WithContextMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixinWithHeapInternals_2::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable_2<WithZoneMixinTestWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixinVtable_2::<WithZoneMixinTestWithIsolate> {
        destroy: WithContextMixinVtable::<WithZoneMixinTestWithIsolate>::destroy,
        delete: |p0| unsafe {
            WithContextMixinVtable::<WithZoneMixinTestWithIsolate>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Construct_2
    for WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(this)
    }
}

impl Destroy_2
    for WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

impl PrintExtension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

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
        (*this).base.vptr = &raw const PRINT_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut v8_isolate::Isolate,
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
                if Utf8Value::deref(str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(Utf8Value::deref(str_)));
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
    pub get_native_function_template:
        unsafe fn(*mut PrintExtension, *mut v8_isolate::Isolate, usize) -> Local<FunctionTemplate>,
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

impl Construct for PrintExtension {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { PrintExtension::construct(this) }
}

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
        (*this).base.vptr = &raw const STREAMER_THREAD_VTABLE.0.0.slots as *const rt::Table;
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
pub unsafe fn try_run_js(
    isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    source: *const i8,
) -> MaybeLocal<Value> {
    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js_isolate_context(isolate, context, source)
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
        this.base.base.vptr = &raw const STATIC_ONE_BYTE_RESOURCE_VTABLE.0.0.slots as *const rt::Table;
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
    pub unaccount: unsafe fn(*mut StaticOneByteResource, *mut v8_isolate::Isolate),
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

pub type WithInternalIsolateMixinTestWithPlatform = WithInternalIsolateMixin<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
    >,
>;

impl WithInternalIsolateMixinTestWithPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_isolate_mixin_with_isolate_scope_mixin_with_context_mixin(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters,
            >,
        )
    }

    #[inline]
    pub unsafe fn run_js_object(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::EnableCounters as u32 },
        >(this, source))
    }
}

pub type WithInternalIsolateMixinTestWithContext = WithInternalIsolateMixin<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl WithInternalIsolateMixinTestWithContext {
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
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run_js_heap_object(this: *mut Self, source: *const i8) -> Handle<HeapObject> {
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_object(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_regexp(this: *mut Self, source: *const i8) -> Handle<JSRegExp> {
        cast::<Handle<Object>, Handle<JSRegExp>, JSRegExp, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_smi(this: *mut Self, source: *const i8) -> Handle<Smi> {
        cast::<Handle<Object>, Handle<Smi>, Smi, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_string(this: *mut Self, source: *const i8) -> Handle<String> {
        cast::<Handle<Object>, Handle<String>, String, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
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
        Utils::open_handle_data(Local::<Value>::deref(&WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::run_js_external_one_byte_string_resource(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            source,
        )) as *const Data)
    }
}

pub type WithInternalIsolateMixinCompileType =
    WithInternalIsolateMixin<WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>>;

impl WithInternalIsolateMixinCompileType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::destroy(
            this as *mut WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>::construct(
            this as *mut WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn isolate_compile_type(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateScopeMixinVtable::<WithIsolateMixinCompileType>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>,
        )
    }
}

pub type WithInternalIsolateMixinTestJSSharedMemoryWithContext = WithInternalIsolateMixin<
    WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
>;

impl WithInternalIsolateMixinTestJSSharedMemoryWithContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

impl WithInternalIsolateMixin<WithContextMixinVtable<WithFinalizationRegistryMixin>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::destroy(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<WithFinalizationRegistryMixin>::construct(
            this as *mut WithContextMixinVtable<WithFinalizationRegistryMixin>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_WITH_CONTEXT_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn run_js_js_array(this: *mut Self, source: *const i8) -> Handle<JSArray> {
        cast::<Handle<Object>, Handle<JSArray>, JSArray, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_bound_function(this: *mut Self, source: *const i8) -> Handle<JSBoundFunction> {
        cast::<Handle<Object>, Handle<JSBoundFunction>, JSBoundFunction, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_promise(this: *mut Self, source: *const i8) -> Handle<JSPromise> {
        cast::<Handle<Object>, Handle<JSPromise>, JSPromise, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_proxy(this: *mut Self, source: *const i8) -> Handle<JSProxy> {
        cast::<Handle<Object>, Handle<JSProxy>, JSProxy, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(this: *mut Self, source: *const i8) -> Handle<JSReceiver> {
        cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestJSSharedMemoryWithPlatform>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinSharedHeapEmptyTestPlatform>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin::destroy(
            this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin::construct(
            this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin::i_isolate(
            this as *const WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin,
        )
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn factory_test_with_platform(this: *const Self) -> *mut Factory {
        isolate::Isolate::factory(
            Self::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this),
        )
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        )
    }

    #[inline]
    pub unsafe fn native_context_test_with_platform(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::from_handle(isolate::Isolate::native_context(
            Self::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this),
        ))
    }

    #[inline]
    pub unsafe fn run_js_heap_object(this: *mut Self, source: *const i8) -> Handle<HeapObject> {
        cast::<Handle<Object>, Handle<HeapObject>, HeapObject, Object>(Self::run_js_internal::<
            WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_function_test_with_platform(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Self::run_js_internal::<
            WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_object(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        cast::<Handle<Object>, Handle<JSObject>, JSObject, Object>(Self::run_js_internal::<
            WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(this: *mut Self, source: *const i8) -> Handle<JSReceiver> {
        cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(Self::run_js_internal::<
            WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_object(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js_internal_context(
        this: *mut Self,
        context: Local<Context>,
        source: *const i8,
    ) -> Handle<Object> {
        Utils::open_handle_data(Local::<Value>::deref(&WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithCppHeap,
        >::run_js_context(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            context,
            source,
        )) as *const Data)
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>::destroy(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>::construct(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>::destroy(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>::construct(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>::destroy(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>::construct(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>);
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin::destroy(this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin::construct(this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin);
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap_with_isolate_mixin_with_isolate_scope_mixin(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin::i_isolate(this as *const WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin)
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2::destroy(
            this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2::construct(
            this as *mut WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_2_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(
        this: *const Self,
    ) -> *mut isolate::Isolate {
        WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2::i_isolate(
            this as *const WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2,
        )
    }
}

impl Destroy_2 for WithInternalIsolateMixinTestWithContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WithInternalIsolateMixinTestWithContext::destroy(this) }
}

impl<TMixin: Copy> WithInternalIsolateMixin<TMixin> {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory { isolate::Isolate::factory(Self::isolate(this)) }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )
    }

    #[inline]
    pub unsafe fn run_js_internal<T: Copy, const N: u32>(this: *mut Self, source: *const i8) -> Handle<Object> {
        Utils::open_handle_data(Local::<Value>::deref(&WithIsolateScopeMixinVtable::<WithIsolateMixin<T, N>>::run_js(
            this as *mut WithIsolateScopeMixinVtable<WithIsolateMixin<T, N>>,
            source,
        )) as *const Data)
    }

    #[inline]
    pub unsafe fn random_number_generator(this: *const Self) -> *mut RandomNumberGenerator {
        isolate::Isolate::random_number_generator(Self::isolate(this))
    }
}

impl<T: Copy> WithInternalIsolateMixin<WithContextMixinVtable<T>> {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::from_handle(isolate::Isolate::native_context(Self::isolate(this)))
    }

    #[inline]
    pub unsafe fn run_js_js_function_str(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<Object>, Handle<JSFunction>, JSFunction, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }

    #[inline]
    pub unsafe fn run_js(this: *mut Self, source: *const i8) -> Handle<Object> {
        cast::<Handle<Object>, Handle<Object>, Object, Object>(Self::run_js_internal::<
            WithDefaultPlatformMixinVtable<Test>,
            { CountersMode::NoCounters as u32 },
        >(this, source))
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>> {
    #[inline]
    pub unsafe fn run_js_context<T: Copy>(this: *mut Self, context: Local<Context>, source: *const i8) -> Handle<T> {
        cast::<Handle<Object>, Handle<T>, T, Object>(WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        >::run_js_internal_context(this, context, source))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_2<TMixin> {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub setup: unsafe fn(*mut WithInternalIsolateMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type WithInternalIsolateMixinVtableTestWithPlatform = WithInternalIsolateMixin_2<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinEnableCounters>,
    >,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableTestWithPlatform>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtableTestWithPlatform {
        destroy: WithInternalIsolateMixinTestWithPlatform::destroy,
        delete: |p0| unsafe {
            WithInternalIsolateMixinTestWithPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithInternalIsolateMixinVtableTestWithContext = WithInternalIsolateMixin_2<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableTestWithContext>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtableTestWithContext {
        destroy: WithInternalIsolateMixinTestWithContext::destroy,
        delete: |p0| unsafe {
            WithInternalIsolateMixinTestWithContext::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithInternalIsolateMixinVtableCompileType =
    WithInternalIsolateMixin_2<WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinCompileType>>>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableCompileType>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixinVtableCompileType {
            destroy: WithInternalIsolateMixinCompileType::destroy,
            delete: |p0| unsafe {
                WithInternalIsolateMixinCompileType::destroy(p0);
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
            WithInternalIsolateMixinCompileType,
            base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithInternalIsolateMixinCompileType::destroy((p0 as *mut u8).sub(offset_of!(
                    WithInternalIsolateMixinCompileType,
                    base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WithInternalIsolateMixinCompileType)
            },
            delete: |p0| unsafe {
                WithInternalIsolateMixinCompileType::destroy((p0 as *mut u8).sub(offset_of!(
                    WithInternalIsolateMixinCompileType,
                    base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WithInternalIsolateMixinCompileType);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithInternalIsolateMixinCompileType,
                    base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type WithInternalIsolateMixinVtableTestJSSharedMemoryWithContext = WithInternalIsolateMixin_2<
    WithContextMixinVtable<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableTestJSSharedMemoryWithContext>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixinVtableTestJSSharedMemoryWithContext {
        destroy: WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy,
        delete: |p0| unsafe {
            WithInternalIsolateMixinTestJSSharedMemoryWithContext::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_WITH_CONTEXT_MIXIN_VTABLE:
    rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithContextMixinVtable<WithFinalizationRegistryMixin>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_2::<WithContextMixinVtable<WithFinalizationRegistryMixin>> {
            destroy: WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::destroy,
            delete: |p0| unsafe {
                WithInternalIsolateMixin::<WithContextMixinVtable<WithFinalizationRegistryMixin>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixin_2<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_2::<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots:
        WithInternalIsolateMixin_2::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>> {
            destroy: WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>,
            >::destroy,
            delete: |p0| unsafe {
                WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            WithInternalIsolateMixin_2::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>> {
                destroy: WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>,
                >::destroy,
                delete: |p0| unsafe {
                    WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinSharedHeapEmptyTestPlatform>>::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
                tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
                test_body: |p0| rt::pure_virtual(),
                setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            },
    },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixin_2<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_2::<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
    > {
        destroy: WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
        >::destroy,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
                >,
            >::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_2_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_2<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithInternalIsolateMixin_2::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2> { destroy: WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::destroy, delete: |p0| unsafe {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl Construct_2 for WithInternalIsolateMixinTestWithContext {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WithInternalIsolateMixinTestWithContext::construct(this) }
}

pub trait Isolate: Sized {
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate;
}

impl<T: Copy> Isolate for WithInternalIsolateMixin<WithContextMixinVtable<T>> {
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<WithContextMixinVtable<T>>::isolate(this)
    }
}

impl Isolate
    for WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >
{
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::isolate(this)
    }
}

impl Isolate
    for WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>
{
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>::isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(this)
    }
}

impl Isolate for WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>> {
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::isolate_test_with_platform_with_cpp_heap_with_isolate_mixin_with_isolate_scope_mixin(this)
    }
}

impl Isolate
    for WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>
{
    #[inline(always)]
    unsafe fn isolate(this: *const Self) -> *mut isolate::Isolate {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::isolate_test_with_platform_with_cpp_heap_with_custom_space_with_isolate_mixin_with_isolate_scope_mixin(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin<TMixin> {
    pub base: TMixin,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

pub type WithZoneMixinTestWithContext = WithZoneMixin<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl WithZoneMixinTestWithContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixinVtable<Test>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type WithZoneMixinValueTypeBool = WithZoneMixin<WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>>;

impl WithZoneMixinValueTypeBool {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.1.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<TestWithParam<TupleBoolValueType>>::construct(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type WithZoneMixinValueTypeSharedFlag =
    WithZoneMixin<WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>>;

impl WithZoneMixinValueTypeSharedFlag {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.1.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<TestWithParam<TupleSharedFlagStrongAliasValueType>>::construct(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type WithZoneMixinAddressType = WithZoneMixin<WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>>;

impl WithZoneMixinAddressType {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE.0.1.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>>::construct(
            this as *mut WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithInternalIsolateMixinTestWithContext> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin<WithInternalIsolateMixinCompileType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithInternalIsolateMixinCompileType::destroy(this as *mut WithInternalIsolateMixinCompileType);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinCompileType::construct(this as *mut WithInternalIsolateMixinCompileType);
        *(this as *mut *const rt::Table) = &raw const WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_with_param_interface.vptr =
            &raw const WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

pub type WithZoneMixinTestWithIsolate = WithZoneMixin<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

impl WithZoneMixinTestWithIsolate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"WithZoneMixin".as_ptr());
    }
}

impl Destroy_2 for WithZoneMixin<WithDefaultPlatformMixinVtable<Test>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(this) }
}

impl<TMixin: Copy> WithZoneMixin<TMixin> {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_2<TMixin> {
    pub destroy: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub delete: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub set_up: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub tear_down: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub test_body: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub setup: unsafe fn(*mut WithZoneMixin<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type WithZoneMixinVtableTestWithContext = WithZoneMixin_2<
    WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE: rt::Const<(rt::VTable<WithZoneMixinVtableTestWithContext>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtableTestWithContext {
            destroy: WithZoneMixinTestWithContext::destroy,
            delete: |p0| unsafe {
                WithZoneMixinTestWithContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_2<WithDefaultPlatformMixinVtable<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithZoneMixin_2::<WithDefaultPlatformMixinVtable<Test>> {
        destroy: WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy,
        delete: |p0| unsafe {
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type WithZoneMixinVtableValueTypeBool =
    WithZoneMixin_2<WithDefaultPlatformMixinVtable<TestWithParam<TupleBoolValueType>>>;

pub static WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtableValueTypeBool>,
    rt::VTable<WithParamInterface<TupleBoolValueType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtableValueTypeBool {
            destroy: WithZoneMixinValueTypeBool::destroy,
            delete: |p0| unsafe {
                WithZoneMixinValueTypeBool::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithZoneMixinValueTypeBool, base.base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleBoolValueType> {
            destroy: |p0| unsafe {
                WithZoneMixinValueTypeBool::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinValueTypeBool, base.base.base_with_param_interface))
                        as *mut WithZoneMixinValueTypeBool,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixinValueTypeBool::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinValueTypeBool, base.base.base_with_param_interface))
                        as *mut WithZoneMixinValueTypeBool,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinValueTypeBool, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type WithZoneMixinVtableValueTypeSharedFlag =
    WithZoneMixin_2<WithDefaultPlatformMixinVtable<TestWithParam<TupleSharedFlagStrongAliasValueType>>>;

pub static WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtableValueTypeSharedFlag>,
    rt::VTable<WithParamInterface<TupleSharedFlagStrongAliasValueType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtableValueTypeSharedFlag {
            destroy: WithZoneMixinValueTypeSharedFlag::destroy,
            delete: |p0| unsafe {
                WithZoneMixinValueTypeSharedFlag::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithZoneMixinValueTypeSharedFlag, base.base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<TupleSharedFlagStrongAliasValueType> {
            destroy: |p0| unsafe {
                WithZoneMixinValueTypeSharedFlag::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithZoneMixinValueTypeSharedFlag, base.base.base_with_param_interface))
                        as *mut WithZoneMixinValueTypeSharedFlag,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixinValueTypeSharedFlag::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithZoneMixinValueTypeSharedFlag, base.base.base_with_param_interface))
                        as *mut WithZoneMixinValueTypeSharedFlag,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(WithZoneMixinValueTypeSharedFlag, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type WithZoneMixinVtableAddressType = WithZoneMixin_2<WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>>;

pub static WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtableAddressType>,
    rt::VTable<WithParamInterface<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtableAddressType {
            destroy: WithZoneMixinAddressType::destroy,
            delete: |p0| unsafe {
                WithZoneMixinAddressType::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithZoneMixinAddressType, base.base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<AddressType> {
            destroy: |p0| unsafe {
                WithZoneMixinAddressType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinAddressType, base.base.base_with_param_interface))
                        as *mut WithZoneMixinAddressType,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixinAddressType::destroy(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinAddressType, base.base.base_with_param_interface))
                        as *mut WithZoneMixinAddressType,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(WithZoneMixinAddressType, base.base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_2<WithInternalIsolateMixinTestWithContext>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithZoneMixin_2::<WithInternalIsolateMixinTestWithContext> {
        destroy: WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy,
        delete: |p0| unsafe {
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_2<WithInternalIsolateMixinCompileType>>,
    rt::VTable<WithParamInterface<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_2::<WithInternalIsolateMixinCompileType> {
            destroy: WithZoneMixin::<WithInternalIsolateMixinCompileType>::destroy,
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixinCompileType>::destroy(p0);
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
            WithZoneMixin<WithInternalIsolateMixinCompileType>,
            base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface::<CompileType> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixinCompileType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithInternalIsolateMixinCompileType>,
                    base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>)
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixinCompileType>::destroy((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithInternalIsolateMixinCompileType>,
                    base.base.base.base.base.base.base_with_param_interface
                ))
                    as *mut WithZoneMixin<WithInternalIsolateMixinCompileType>);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    WithZoneMixin<WithInternalIsolateMixinCompileType>,
                    base.base.base.base.base.base.base_with_param_interface
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub type WithZoneMixinVtableTestWithIsolate = WithZoneMixin_2<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
>;

pub static WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(rt::VTable<WithZoneMixinVtableTestWithIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixinVtableTestWithIsolate {
            destroy: WithZoneMixinTestWithIsolate::destroy,
            delete: |p0| unsafe {
                WithZoneMixinTestWithIsolate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Construct_2 for WithZoneMixin<WithDefaultPlatformMixinVtable<Test>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(this) }
}

/// For GTest.
#[inline]
pub unsafe fn print_to(o: TaggedObject, os: *mut basic_ostream) {
    basic_ostream::shl_void(os, o.base.ptr() as *mut rt::c_void);
}

#[inline]
pub unsafe fn print_to_smi(o: TaggedSmi, os: *mut basic_ostream) {
    basic_ostream::shl_void(os, o.base.ptr() as *mut rt::c_void);
}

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
    WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_name_isolate(
        isolate, str_, suffix,
    )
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
    pub slots: VectorFeedbackSlot,
}

impl FeedbackVectorHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorFeedbackSlot::destroy(&raw mut (*this).slots); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, vector: Handle<FeedbackVector>) {
        (*this).vector = vector;
        (*this).slots = VectorFeedbackSlot::new();
        let slot_count =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FeedbackVector::length(vector.arrow().arrow()));
        VectorFeedbackSlot::reserve(&raw mut (*this).slots, slot_count as usize);
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut iter = FeedbackMetadataIterator::new_tagged(FeedbackVector::metadata(vector.arrow().arrow()), no_gc);
        while FeedbackMetadataIterator::has_next(&raw const iter) {
            let slot = FeedbackMetadataIterator::next(&raw mut iter);
            VectorFeedbackSlot::push_back(&raw mut (*this).slots, slot);
        }
    }

    #[inline]
    pub unsafe fn vector(this: *mut Self) -> DirectHandle<FeedbackVector> {
        DirectHandle::<FeedbackVector>::from_handle((*this).vector)
    }

    /// Returns slot identifier by numerical index.
    #[inline]
    pub unsafe fn slot(this: *const Self, index: i32) -> FeedbackSlot {
        *VectorFeedbackSlot::index_const(&raw const (*this).slots, index as usize)
    }

    /// Returns the number of slots in the feedback vector.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { VectorFeedbackSlot::size(&raw const (*this).slots) as i32 }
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
        (*this).base.base.vptr = &raw const FAKE_CODE_EVENT_LOGGER_VTABLE.0.0.slots as *const rt::Table;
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
    pub code_create_event_5: unsafe fn(
        *mut FakeCodeEventLogger,
        u8,
        *const WasmCode,
        ConstVector<i8>,
        basic_string_view<i8, CharTraitsI8>,
        i32,
        i32,
    ),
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
                    CodeTag::code_tag(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::code_create_event_name(
                    p0 as *mut CodeEventLogger,
                    CodeTag::code_tag(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                CodeEventLogger::code_create_event_shared_function_info(
                    p0 as *mut CodeEventLogger,
                    CodeTag::code_tag(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CodeEventLogger::code_create_event_shared_function_info_with_line(
                    p0 as *mut CodeEventLogger,
                    CodeTag::code_tag(p1),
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
                    CodeTag::code_tag(p1),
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
                    DeoptimizeKind::deoptimize_kind(p2),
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
    pub value: basic_string<i8>,
}

impl CrashKeyStore {
    #[inline]
    pub unsafe fn value_for_key(ret: *mut basic_string<i8>, this: *const Self, name: *const basic_string<i8>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        let it = UnorderedMapCrashKeyStoreEntry::find_const(&raw const (*this).entries, name);
        check!(
            !eq_hash_const_iterator::<basic_string<i8>, UniquePtrCrashKeyStoreEntry>(
                it,
                UnorderedMapCrashKeyStoreEntry::end_const(&raw const (*this).entries)
            ),
            c"it != entries_.end()"
        );
        check_not_null!((*it.arrow()).second.get(), c"(it->second.get()) != nullptr");
        <basic_string<i8>>::construct_copy(ret, &raw const (*(*it.arrow()).second.arrow()).value);
    }

    #[inline]
    pub unsafe fn has_key(this: *const Self, name: *const basic_string<i8>) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        !eq_hash_const_iterator::<basic_string<i8>, UniquePtrCrashKeyStoreEntry>(
            UnorderedMapCrashKeyStoreEntry::find_const(&raw const (*this).entries, name),
            UnorderedMapCrashKeyStoreEntry::end_const(&raw const (*this).entries),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        UnorderedMapCrashKeyStoreEntry::size(&raw const (*this).entries)
    }
}

impl CrashKeyStoreEntry {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).value); }
}

impl CrashKeyStore {
    pub unsafe fn allocate_callback_plain(p0: *const i8, p1: i32) -> *mut rt::c_void {
        Self::allocate_callback(p0, CrashKeySize::crash_key_size(p1))
    }
}

impl rt::Destroy for CrashKeyStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashKeyStore) { CrashKeyStore::destroy(this) }
}

impl modules_fuzztest::Construct for CrashKeyStoreEntry {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CrashKeyStoreEntry::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for CrashKeyStoreEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CrashKeyStoreEntry::destroy(this) }
}

/// counter_lookup_callback doesn't pass through any state information about
/// the current Isolate, so we have to store the current counter map somewhere.
/// Fortunately tests run serially, so we can just store it in a static global.
pub static CURRENT_COUNTER_MAP: rt::Global<*mut MapI32String> = rt::Global::new(std::ptr::null_mut::<MapI32String>());

pub static CPP_HEAP: rt::Global<UniquePtrCppHeap> = rt::Global::zeroed();

pub unsafe fn start_cpp_heap() {
    rt::at_exit!(CPP_HEAP.p());
}

impl IsolateWrapper {
    /// `use_statically_set_cpp_heap` exists to avoid TSAN issues, see the comment
    /// on `cpp_heap`.
    pub unsafe fn construct(this: *mut Self, counters_mode: CountersMode, use_statically_set_cpp_heap: bool) {
        (*this).array_buffer_allocator =
            UniquePtrArrayBufferAllocator::with_p(ArrayBufferAllocator::new_default_allocator());
        (*this).counter_map = UniquePtrStringMap::new();
        check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator.get();
        if use_statically_set_cpp_heap {
            (*create_params).cpp_heap = UniquePtrCppHeap::release(CPP_HEAP.p());
        }
        if matches!(counters_mode, CountersMode::EnableCounters) {
            UniquePtrStringMap::assign_move_string(
                &raw mut (*this).counter_map,
                &mut rt::scoped(make_unique_2::<MapI32String>()).0,
            );
            *CURRENT_COUNTER_MAP.p() = (*this).counter_map.get();
            (*create_params).counter_lookup_callback =
                IsolateWrapperClosure_2::to_fn(&IsolateWrapperClosure_2 { _empty: 0 });
        } else {
            (*create_params).counter_lookup_callback =
                IsolateWrapperClosure::to_fn(&IsolateWrapperClosure { _empty: 0 });
        }
        (*this).isolate = v8_isolate::Isolate::make(create_params);
        check_not_null!(Self::isolate(this), c"(isolate()) != nullptr");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapperClosure_2 {
    pub _empty: u8,
}

impl IsolateWrapperClosure_2 {
    #[inline]
    pub unsafe fn __invoke(name: *const i8) -> *mut i32 { Self::call(std::ptr::null::<Self>(), name) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> *mut i32 {
        check_not_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) != nullptr");
        // If the name doesn't exist in the counter map, operator[] will default
        // initialize it to zero.
        {
            rt::temp!(t, basic_string<i8>);
            MapI32String::index_move_2(*CURRENT_COUNTER_MAP.p(), {
                <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
                t.live()
            })
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapperClosure {
    pub _empty: u8,
}

impl IsolateWrapperClosure {
    #[inline]
    pub unsafe fn __invoke(name: *const i8) -> *mut i32 { Self::call(std::ptr::null::<Self>(), name) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> *mut i32 { std::ptr::null_mut::<i32>() }
}

impl IsolateWrapper {
    pub unsafe fn destroy(this: *mut Self) {
        let platform = V8::get_current_platform();
        check_not_null!(platform, c"(platform) != nullptr");
        v8_isolate::Isolate::enter((*this).isolate);
        while pump_message_loop(platform, Self::isolate(this), MessageLoopBehavior::DoNotWait) {}
        v8_isolate::Isolate::exit((*this).isolate);
        v8_isolate::Isolate::dispose((*this).isolate);
        if (*this).counter_map.to_bool() {
            let _cmp = cmp_eq_impl_ptr_2::<MapI32String>(*CURRENT_COUNTER_MAP.p(), (*this).counter_map.get());
            rt::check!(_cmp, v8_fatal, c"kCurrentCounterMap == counter_map_.get()");
            *CURRENT_COUNTER_MAP.p() = std::ptr::null_mut::<MapI32String>();
        } else {
            check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        }
        UniquePtrStringMap::destroy_i32(&raw mut (*this).counter_map);
        UniquePtrArrayBufferAllocator::destroy::<(), (), ()>(&raw mut (*this).array_buffer_allocator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IsolateWrapper::destroy(this) }
}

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
        let _cmp = cmp_eq_impl_ptr_2::<Self>(this, *G_CURRENT_CRASH_KEY_STORE.p());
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

    pub unsafe fn set_callback(crash_key: *mut rt::c_void, value: basic_string_view<i8, CharTraitsI8>) {
        check_not_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) != nullptr");
        Self::set_value(*G_CURRENT_CRASH_KEY_STORE.p(), crash_key, value);
    }

    pub unsafe fn key_names(ret: *mut UnorderedSetString, this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex));
        *ret = UnorderedSetString::new();
        let _names = rt::guard(ret);
        UnorderedSetString::reserve(ret, UnorderedMapCrashKeyStoreEntry::size(&raw const (*this).entries));
        let mut begin = UnorderedMapCrashKeyStoreEntry::begin_const(&raw const (*this).entries);
        let end = UnorderedMapCrashKeyStoreEntry::end_const(&raw const (*this).entries);
        while !eq_hash_const_iterator::<basic_string<i8>, UniquePtrCrashKeyStoreEntry>(begin, end) {
            let parts = begin.deref();
            let name = &raw const (*parts).first;
            UnorderedSetString::insert_x(ret, name);
            __hash_map_const_iterator::<HashConstIteratorString_3>::inc(&raw mut begin);
        }
        core::mem::forget(_names);
    }

    pub unsafe fn allocate_key(this: *mut Self, mut key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let PairStringHashValueTypeHashNodePtrHashIteratorHashMapIteratorBool_4 { first: it, second: inserted } =
            UnorderedMapCrashKeyStoreEntry::emplace_move::<*mut *const i8, *mut rt::c_void>(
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
            UniquePtrCrashKeyStoreEntry::assign_move_unique_ptr_move(
                &raw mut (*it.arrow()).second,
                &mut rt::scoped(make_unique_3::<CrashKeyStoreEntry>()).0,
            );
        }
        let entry_ptr = (*it.arrow()).second.get();
        (*entry_ptr).size = size;
        <basic_string<i8>>::clear(&raw mut (*entry_ptr).value);
        entry_ptr as *mut rt::c_void
    }

    pub unsafe fn set_value(this: *mut Self, crash_key: *mut rt::c_void, value: basic_string_view<i8, CharTraitsI8>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        let entry = crash_key as *mut CrashKeyStoreEntry;
        let mut found = false;
        let mut begin = UnorderedMapCrashKeyStoreEntry::begin(&raw mut (*this).entries);
        let end = UnorderedMapCrashKeyStoreEntry::end(&raw mut (*this).entries);
        while !eq::<basic_string<i8>, UniquePtrCrashKeyStoreEntry>(begin, end) {
            let parts = begin.deref() as *const PairStringBasicStringConstCrashKeyStoreEntry;
            let entry_holder = &raw const (*parts).second;
            if (*entry_holder).get() == entry {
                found = true;
                break;
            }
            __hash_map_iterator::<HashIteratorString_8>::inc(&raw mut begin);
        }
        check!(found, c"found");
        <basic_string<i8>>::assign_str_wrap_iter::<i8>(&raw mut (*entry).value, value.begin(), value.end());
    }
}
