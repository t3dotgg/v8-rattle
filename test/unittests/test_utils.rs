// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-utils.cc, test/unittests/test-utils.h

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::fuzztests::modules_fuzztest::WithModuleFeatureFlagsMixin;
use crate::imports::strcmp;
use crate::include::{v8_initialization, v8_primitive};
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, MessageLoopBehavior, PriorityMode};
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_callbacks::{CrashKeySize, NO_GC_CALLBACK_FLAGS};
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_extension::Extension;
use crate::include::v8_external::External;
use crate::include::v8_function_callback::{FunctionCallbackInfo, GetIsolate, PropertyCallbackInfo};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{
    ExternalOneByteStringResource, ExternalStringResourceBase, NewStringType, Number, SharedMemoryUsageRecorder,
    Utf8Value,
};
use crate::include::v8_script::{NoCacheReason, Script, ScriptCompiler, ScriptCompilerSource, ScriptStreamingTask};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::map::MapI32String;
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, make_unique, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsU16, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::lib::unordered_map::{UnorderedMapCrashKeyStoreEntry, eq, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::PairStringHashValueTypeHashMapIteratorBool;
use crate::lib::vector::vector;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_not_null, check_null};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strings::snprintf;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SharedFlag};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins_utils::New;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationSpace, DeoptimizeKind, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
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
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor, TransitionsAccessorEncoding};
use crate::src::utils::allocation::new_array;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::api::interceptor_unittest::InterceptorData;
use crate::test_::unittests::copies::lib::memory::make_unique_string;
use crate::test_::unittests::copies::lib::tuple::TupleValueTypeSharedFlagSharedFlagTag;
use crate::test_::unittests::execution::microtask_queue_unittest::WithFinalizationRegistryMixin;
use crate::test_::unittests::heap::heap_utils;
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
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestSetupShouldBeSpelledSetUp, TestWithParam, WithParamInterfaceVtable,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const TEST_CONFIG_TAG: u16 = 14;

const _: () = assert!((TEST_CONFIG_TAG as i32) < 40);

/// Used for wrapping passing raw pointers to Api callbacks.
pub unsafe fn make_data(isolate: Ptr<Isolate>, pointer: Ptr<rt::c_void>) -> Local<External> {
    External::make(isolate, pointer, TEST_CONFIG_TAG)
}

/// Unwraps raw pointer passed to Api callbacks.
pub unsafe fn get_data_value(info: Ptr<FunctionCallbackInfo<Value>>) -> Ptr<InterceptorData> {
    let data = info.data_v2();
    External::cast(data.deref()).value(TEST_CONFIG_TAG).cast()
}

pub unsafe fn get_data<T: Copy, const N: u32>(info: Ptr<PropertyCallbackInfo<T>>) -> Ptr<InterceptorData>
where
    PropertyCallbackInfo<T>: GetIsolate,
{
    let data = info.data_v2::<N>();
    External::cast(data.deref()).value(TEST_CONFIG_TAG).cast()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin<TMixin> {
    pub base: TMixin,
    pub platform: unique_ptr<Platform, default_delete<Platform>>,
}

rt::derives!([TMixin: Copy] WithDefaultPlatformMixin<TMixin>, base: TMixin);

pub type TestWithPlatform = WithDefaultPlatformMixin<Test>;

pub type WithDefaultPlatformMixinValueType =
    WithDefaultPlatformMixin<TestWithParam<tuple<ValueType, bool, SharedFlag>>>;

pub type TestJSSharedMemoryWithPlatform = WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin>;

pub type SharedHeapEmptyTestPlatform = WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin>;

impl TestWithPlatform {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn platform(&self) -> Ptr<Platform> { self.platform.get() }
}

impl WithDefaultPlatformMixinValueType {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<tuple<ValueType, bool, SharedFlag>>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        TestWithParam::<tuple<ValueType, bool, SharedFlag>>::destroy(self);
    }
}

impl WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        TestWithParam::<TupleValueTypeSharedFlagSharedFlagTag>::destroy(self);
    }
}

impl WithDefaultPlatformMixin<TestWithParam<AddressType>> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<AddressType>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE, 1));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE, 1));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        TestWithParam::<AddressType>::destroy(self);
    }
}

impl WithDefaultPlatformMixin<TestWithParam<CompileType>> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithParam::<CompileType>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE, 1));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        TestWithParam::<CompileType>::destroy(self);
    }
}

impl WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithModuleFeatureFlagsMixin::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        WithModuleFeatureFlagsMixin::destroy(self);
    }
}

impl TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn construct(&self) {
        WithJSSharedMemoryFeatureFlagsMixin::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        WithJSSharedMemoryFeatureFlagsMixin::destroy(self);
    }
}

impl WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithShadowRealmFeatureFlagsMixin::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        WithShadowRealmFeatureFlagsMixin::destroy(self);
    }
}

impl WithDefaultPlatformMixin<WithSmallHeapFlagsMixin> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithSmallHeapFlagsMixin::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        WithSmallHeapFlagsMixin::destroy(self);
    }
}

impl SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn construct(&self) {
        WithEmptySharedHeapFlagsMixin::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE));
        self.m().platform = unique_ptr::<Platform, default_delete<Platform>>::new();
        self.platform.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(new_default_platform(
                0,
                IdleTaskSupport::Enabled,
                InProcessStackDumping::Disabled,
                unique_ptr::new(),
                PriorityMode::DontApply,
            ))
            .0,
        ));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        V8::initialize_platform_for_testing(self.platform.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        V8_FLAGS.freeze_flags_after_init.set(false);
        v8_initialization::V8::initialize();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE));
        check_not_null!(self.platform.get(), c"(platform_.get()) != nullptr");
        v8_initialization::V8::dispose();
        v8_initialization::V8::dispose_platform();
        self.platform.destroy::<(), (), (), ()>();
        WithEmptySharedHeapFlagsMixin::destroy(self);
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
        type_info: ptr::null(),
        slots: TestWithPlatformVtable {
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

pub type WithDefaultPlatformMixinVtable_2 =
    WithDefaultPlatformMixinVtable<TestWithParam<tuple<ValueType, bool, SharedFlag>>>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable_2>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithDefaultPlatformMixinVtable_2 {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                    .cast::<WithDefaultPlatformMixinValueType>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                    .cast::<WithDefaultPlatformMixinValueType>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(WithDefaultPlatformMixinValueType, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<AddressType>>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<AddressType>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<AddressType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<AddressType>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithDefaultPlatformMixin<TestWithParam<AddressType>>,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<TestWithParam<CompileType>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithDefaultPlatformMixinVtable::<TestWithParam<CompileType>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<CompileType>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        base.base_with_param_interface
                    ))
                    .cast::<WithDefaultPlatformMixin<TestWithParam<CompileType>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                            base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithModuleFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithModuleFeatureFlagsMixin> {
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

pub type TestJSSharedMemoryWithPlatformVtable = WithDefaultPlatformMixinVtable<WithJSSharedMemoryFeatureFlagsMixin>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithPlatformVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestJSSharedMemoryWithPlatformVtable {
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

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithShadowRealmFeatureFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithShadowRealmFeatureFlagsMixin> {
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

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin> {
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

pub type SharedHeapEmptyTestPlatformVtable = WithDefaultPlatformMixinVtable<WithEmptySharedHeapFlagsMixin>;

pub static WITH_DEFAULT_PLATFORM_MIXIN_TEST_WITH_EMPTY_SHARED_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<SharedHeapEmptyTestPlatformVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SharedHeapEmptyTestPlatformVtable {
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

rt::forward!(TestWithPlatform as heap_utils::Destroy: destroy(&self) = Self::destroy);
rt::forward!(WithDefaultPlatformMixin<WithSmallHeapFlagsMixin> as heap_utils::Destroy: destroy(&self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithJSSharedMemoryFeatureFlagsMixin {
    pub base: Test,
}

rt::derives!(WithJSSharedMemoryFeatureFlagsMixin, base: Test);

impl WithJSSharedMemoryFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_JS_SHARED_MEMORY_FEATURE_FLAGS_MIXIN_VTABLE));
        V8_FLAGS.shared_strings.set(true);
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
    type_info: ptr::null(),
    slots: WithJSSharedMemoryFeatureFlagsMixinVtable {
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
pub struct WithShadowRealmFeatureFlagsMixin {
    pub base: Test,
}

rt::derives!(WithShadowRealmFeatureFlagsMixin, base: Test);

impl WithShadowRealmFeatureFlagsMixin {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        V8_FLAGS.harmony_shadow_realm.set(true);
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
    type_info: ptr::null(),
    slots: WithShadowRealmFeatureFlagsMixinVtable {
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
    pub isolate: Ptr<Isolate>,
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.isolate.cast() }

    #[inline]
    pub unsafe fn set_cpp_heap_for_next_isolate(mut cpp_heap: unique_ptr<CppHeap, default_delete<CppHeap>>) {
        let _cpp_heap = rt::guard(cpp_heap.p());
        CPP_HEAP.p().assign_move::<(), (), ()>(cpp_heap.p());
    }
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::destroy(&*this) }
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
    pub unsafe fn destroy(&self) {
        self.context_scope.destroy();
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        self.isolate_wrapper.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.isolate_wrapper.construct(CountersMode::NoCounters, false);
        self.m().isolate_scope = IsolateScope::new(self.isolate_wrapper.isolate());
        self.m().handle_scope = HandleScope::new(self.isolate_wrapper.isolate());
        self.m().context = Context::make(
            self.isolate_wrapper.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        self.context_scope.construct(self.context);
    }

    #[inline]
    pub unsafe fn v8_isolate(&self) -> Ptr<Isolate> { self.isolate_wrapper.isolate() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.v8_isolate().cast() }
}

impl rt::Destroy for IsolateWithContextWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWithContextWrapper) { IsolateWithContextWrapper::destroy(&*this) }
}

///
/// A set of mixins from which the test fixtures will be constructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin<TMixin, const COUNTERS_MODE: u32> {
    pub base: TMixin,
    pub isolate_wrapper: IsolateWrapper,
}

rt::derives!([TMixin: Copy, const COUNTERS_MODE: u32] WithIsolateMixin<TMixin, COUNTERS_MODE>, base: TMixin);

impl WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_default_platform_mixin_enable_counters(&self) {
        self.m().vptr = Ptr::new(rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE
        ));
        self.isolate_wrapper.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_default_platform_mixin_enable_counters(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE
        ));
        self.isolate_wrapper.construct(CountersMode::EnableCounters, true);
    }
}

impl WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_default_platform_mixin_no_counters(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE));
        self.isolate_wrapper.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_default_platform_mixin_no_counters(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_compile_type(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.isolate_wrapper.destroy();
        WithDefaultPlatformMixin::<TestWithParam<CompileType>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_compile_type(&self) {
        WithDefaultPlatformMixin::<TestWithParam<CompileType>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_module_feature_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_module_feature_flags_mixin(&self) {
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.isolate_wrapper.destroy();
        TestJSSharedMemoryWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(&self) {
        TestJSSharedMemoryWithPlatform::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_shadow_realm_feature_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_shadow_realm_feature_flags_mixin(&self) {
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_shared_heap_empty_test_platform(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE));
        self.isolate_wrapper.destroy();
        SharedHeapEmptyTestPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(&self) {
        SharedHeapEmptyTestPlatform::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_single_threaded_default_platform_mixin(&self) {
        self.m().vptr =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithSingleThreadedDefaultPlatformMixin::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_single_threaded_default_platform_mixin(&self) {
        WithSingleThreadedDefaultPlatformMixin::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.isolate_wrapper.destroy();
        WithCppHeapWithCustomSpace::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithCppHeapWithCustomSpace::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithMockPlatformMixin::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_mock_platform_mixin(&self) {
        WithMockPlatformMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
        self.isolate_wrapper.destroy();
        WithCppHeap::<TestWithPlatform>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(&self) {
        WithCppHeap::<TestWithPlatform>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl
    WithIsolateMixin<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_small_heap_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_small_heap_flags_mixin(&self) {
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_stress_compaction(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
        self.isolate_wrapper.destroy();
        WithCppHeap::<WithStressCompaction>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(&self) {
        WithCppHeap::<WithStressCompaction>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WithCppHeap::<WithMemoryReducerMockPlatformMixin>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(&self) {
        WithCppHeap::<WithMemoryReducerMockPlatformMixin>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.isolate_wrapper.destroy();
        WithCppHeapWithAllocationBeforeConfigureHeap::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        WithCppHeapWithAllocationBeforeConfigureHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.isolate_wrapper.destroy();
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        streaming_compilation_unittest::WithMockPlatformMixin::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        streaming_compilation_unittest::WithMockPlatformMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE));
        self.isolate_wrapper.destroy();
        wasm_metrics_unittest::WithMockPlatformMixin::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        wasm_metrics_unittest::WithMockPlatformMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE));
        self.isolate_wrapper.destroy();
        WasmUninitializedTestBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(&self) {
        WasmUninitializedTestBase::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE));
        self.isolate_wrapper.construct(CountersMode::NoCounters, true);
    }
}

impl<TMixin: Copy, const COUNTERS_MODE: u32> WithIsolateMixin<TMixin, COUNTERS_MODE> {
    #[inline]
    pub unsafe fn v8_isolate(&self) -> Ptr<Isolate> { self.isolate_wrapper.isolate() }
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_ENABLE_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<TestWithPlatform, { CountersMode::EnableCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_default_platform_mixin_enable_counters() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_default_platform_mixin_enable_counters();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<TestWithPlatform, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<TestWithPlatform, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_default_platform_mixin_no_counters() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_default_platform_mixin_no_counters();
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
        type_info: ptr::null(),
        slots: WithIsolateMixinVtable::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        > {
            destroy: |p0| unsafe { (*p0).destroy_compile_type() },
            delete: |p0| unsafe {
                (*p0).destroy_compile_type();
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                            { CountersMode::NoCounters as u32 },
                        >,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >>()
                    .destroy_compile_type()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithIsolateMixin<
                            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                            { CountersMode::NoCounters as u32 },
                        >,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithIsolateMixin<
                        WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                        { CountersMode::NoCounters as u32 },
                    >>()
                    .destroy_compile_type();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithIsolateMixin<
                                WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                                { CountersMode::NoCounters as u32 },
                            >,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_module_feature_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_module_feature_flags_mixin();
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

pub static WITH_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_js_shared_memory_with_platform() },
        delete: |p0| unsafe {
            (*p0).destroy_test_js_shared_memory_with_platform();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_shadow_realm_feature_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_shadow_realm_feature_flags_mixin();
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

pub static WITH_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_shared_heap_empty_test_platform() },
        delete: |p0| unsafe {
            (*p0).destroy_shared_heap_empty_test_platform();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_single_threaded_default_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_single_threaded_default_platform_mixin();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_mock_platform_mixin();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_small_heap_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_small_heap_flags_mixin();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_stress_compaction() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_stress_compaction();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        WithCppHeap<WithMemoryReducerMockPlatformMixin>,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_memory_reducer_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_memory_reducer_mock_platform_mixin();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE: rt::Const<
    (
        rt::VTable<
            WithIsolateMixinVtable<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    ),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap();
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

pub static WITH_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<
            streaming_compilation_unittest::WithMockPlatformMixin,
            { CountersMode::NoCounters as u32 },
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<
        streaming_compilation_unittest::WithMockPlatformMixin,
        { CountersMode::NoCounters as u32 },
    > {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe {
            Ptr::new(p0 as *mut streaming_compilation_unittest::WithMockPlatformMixin).tear_down()
        },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixinVtable<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut wasm_metrics_unittest::WithMockPlatformMixin).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_ISOLATE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_WASM_TRAP_HANDLER_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixinVtable<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateMixinVtable::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }> {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin();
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
pub struct WithIsolateScopeMixin<TMixin> {
    pub base: TMixin,
    pub isolate_scope: IsolateScope,
    pub handle_scope: HandleScope,
}

rt::derives!([TMixin: Copy] WithIsolateScopeMixin<TMixin>, base: TMixin);

impl WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin_enable_counters(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_enable_counters(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin_enable_counters(&self) {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>::construct_test_with_platform_with_default_platform_mixin_enable_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_ENABLE_COUNTERS_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

pub type TestWithIsolate =
    WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>>;

impl TestWithIsolate {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin_no_counters(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_default_platform_mixin_no_counters(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin_no_counters(&self) {
        WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_default_platform_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE));
        self.m().isolate_scope = IsolateScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        self.m().handle_scope = HandleScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
    }

    #[inline]
    pub unsafe fn make_name_isolate(
        isolate: Ptr<isolate::Isolate>,
        str_: Ptr<i8>,
        suffix: i32,
    ) -> DirectHandle<String> {
        rt::local!(buffer, array<i8, 128>);
        snprintf(span::from_array_mut(buffer), c"%s%d".p(), rt::va!(str_, suffix));
        DirectHandle::from_handle(Self::make_string_isolate(isolate, buffer.data_mut()))
    }

    #[inline]
    pub unsafe fn make_name(&self, str_: Ptr<i8>, suffix: i32) -> DirectHandle<String> {
        Self::make_name_isolate(self.i_isolate(), str_, suffix)
    }

    #[inline]
    pub unsafe fn make_string_isolate(isolate: Ptr<isolate::Isolate>, str_: Ptr<i8>) -> Handle_2<String> {
        let factory = isolate.factory();
        factory.internalize_utf8_string(string_view::from_value(str_))
    }

    #[inline]
    pub unsafe fn make_string(&self, str_: Ptr<i8>) -> Handle_2<String> {
        Self::make_string_isolate(self.i_isolate(), str_)
    }

    #[inline]
    pub unsafe fn get_global_isolate(isolate: Ptr<isolate::Isolate>, name: Ptr<i8>) -> DirectHandle<JSFunction> {
        let str_name = <DirectHandle<String>>::from_handle(
            isolate.factory().internalize_utf8_string(string_view::from_value(name)),
        );
        let value = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_handle_js_global_object(isolate.global_object()),
                DirectHandle::from_direct_handle(str_name),
            )
            .to_handle_checked_2(),
        );
        cast::<JSFunction, Object, _, _>(value)
    }

    #[inline]
    pub unsafe fn get_global(&self, name: Ptr<i8>) -> DirectHandle<JSFunction> {
        Self::get_global_isolate(self.i_isolate(), name)
    }

    #[inline]
    pub unsafe fn try_run_js_isolate_context(
        isolate: Ptr<Isolate>,
        context: Local<Context>,
        source: Ptr<i8>,
    ) -> MaybeLocal<Value> {
        Self::try_run_js_context(
            context,
            Ptr::to(&mut v8_primitive::String::new_from_utf8(isolate, source, NewStringType::Normal, -1))
                .to_local_checked(),
        )
    }

    #[inline]
    pub unsafe fn run_js_external_one_byte_string_resource(
        &self,
        source: Ptr<ExternalOneByteStringResource>,
    ) -> Local<Value> {
        self.run_js_string(
            Ptr::to(&mut v8_primitive::String::new_external_one_byte(
                WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
                source,
            ))
            .to_local_checked(),
        )
    }

    #[inline]
    pub unsafe fn compile_with_origin(
        &self,
        source: Local<v8_primitive::String>,
        origin_url: Local<v8_primitive::String>,
        is_shared_cross_origin: bool,
    ) -> Local<Script> {
        let isolate = Isolate::get_current();
        rt::local!(
            origin = ScriptOrigin::construct(
                Local::from_local(origin_url),
                0,
                0,
                is_shared_cross_origin,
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
            script_source = ScriptCompilerSource::with_origin(source, origin, Ptr::null(), Ptr::null())
        );
        Ptr::to(&mut ScriptCompiler::compile(
            isolate.get_current_context(),
            script_source.p(),
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ))
        .to_local_checked()
    }

    #[inline]
    pub unsafe fn new_number(&self, value: f64) -> Local<Number> {
        Number::make_f64(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            value,
        )
    }

    #[inline]
    pub unsafe fn expect_string(&self, code: Ptr<i8>, expected: Ptr<i8>) {
        let result = self.run_js(code);
        check!(result.is_string(), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(Isolate::get_current(), result));
        check_eq!(0, strcmp(expected.raw(), (*utf8).deref_mut().raw()), c"0 == strcmp(expected, *utf8)");
    }
}

pub type WithIsolateScopeMixinCompileType = WithIsolateScopeMixin<
    WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
>;

impl WithIsolateScopeMixinCompileType {
    #[inline]
    pub unsafe fn destroy_compile_type(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::destroy_compile_type(self);
    }

    #[inline]
    pub unsafe fn construct_compile_type(&self) {
        WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::construct_compile_type(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.m().isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        self.m().handle_scope = HandleScope::new(WithIsolateMixin::<
            WithDefaultPlatformMixin<TestWithParam<CompileType>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_module_feature_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>::destroy_test_with_module_feature_flags_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_module_feature_flags_mixin(&self) {
        WithIsolateMixin::<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>::construct_test_with_module_feature_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_MODULE_FEATURE_FLAGS_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::destroy_test_js_shared_memory_with_platform(self);
    }

    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(&self) {
        WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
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
    pub unsafe fn destroy_test_with_shadow_realm_feature_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_shadow_realm_feature_flags_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_shadow_realm_feature_flags_mixin(&self) {
        WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_shadow_realm_feature_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SHADOW_REALM_FEATURE_FLAGS_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_shared_heap_empty_test_platform(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::destroy_shared_heap_empty_test_platform(self);
    }

    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(&self) {
        WithIsolateMixin::<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>::construct_shared_heap_empty_test_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl
    WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>>
{
    #[inline]
    pub unsafe fn destroy_test_with_single_threaded_default_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_single_threaded_default_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_single_threaded_default_platform_mixin(&self) {
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_test_with_single_threaded_default_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_custom_space(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_mock_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_mock_platform_mixin(&self) {
        WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(&self) {
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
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
    pub unsafe fn destroy_test_with_small_heap_flags_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_small_heap_flags_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_small_heap_flags_mixin(&self) {
        WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_small_heap_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SMALL_HEAP_FLAGS_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
        self.m().handle_scope = HandleScope::new(WithIsolateMixin::<
            WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self));
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_stress_compaction(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_stress_compaction(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(&self) {
        WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_stress_compaction(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE
        ));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(&self) {
        WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE
        ));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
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
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space(self);
    }

    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithIsolateMixin::<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        WithIsolateMixin::<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl
    WithIsolateScopeMixin<
        WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    >
{
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE
        ));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_mock_platform_mixin(&self) {
        WithIsolateMixin::<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE
        ));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

impl WithIsolateScopeMixin<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn destroy_wasm_uninitialized_test_base_with_isolate_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE));
        self.handle_scope.destroy();
        self.isolate_scope.destroy();
        WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::destroy_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(self);
    }

    #[inline]
    pub unsafe fn construct_wasm_uninitialized_test_base_with_isolate_mixin(&self) {
        WithIsolateMixin::<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>::construct_wasm_uninitialized_test_base_with_wasm_trap_handler_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE));
        self.m().isolate_scope = IsolateScope::new(self.v8_isolate());
        self.m().handle_scope = HandleScope::new(self.v8_isolate());
    }
}

rt::forward!(TestWithIsolate as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_isolate_mixin_no_counters);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_js_shared_memory_with_platform);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_shared_heap_empty_test_platform);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_custom_space);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap);
rt::forward!(WithIsolateScopeMixinTest as Destroy: destroy(&self) = Self::destroy_test_with_small_heap_flags_mixin);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_stress_compaction);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap);
rt::forward!(WithIsolateScopeMixin<WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>> as Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_custom_space);

impl<T: Copy> WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>> {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.v8_isolate() }

    #[inline]
    pub unsafe fn run_js_context(&self, context: Local<Context>, source: Ptr<i8>) -> Local<Value> {
        self.run_js_context_string(
            context,
            Ptr::to(&mut v8_primitive::String::new_from_utf8(self.v8_isolate(), source, NewStringType::Normal, -1))
                .to_local_checked(),
        )
    }

    #[inline]
    pub unsafe fn try_run_js(&self, source: Ptr<i8>) -> MaybeLocal<Value> {
        self.try_run_js_string(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(self.v8_isolate(), source, NewStringType::Normal, -1))
                .to_local_checked(),
        )
    }

    #[inline]
    pub unsafe fn invoke_minor_gc(&self, isolate: Ptr<isolate::Isolate>) {
        let iso: Ptr<isolate::Isolate> = if !isolate.is_null() { isolate } else { self.i_isolate() };
        iso.heap_mut().collect_garbage(
            AllocationSpace::NEW_SPACE,
            GarbageCollectionReason::Testing,
            NO_GC_CALLBACK_FLAGS,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }

    #[inline]
    pub unsafe fn new_string(&self, string: Ptr<i8>) -> Local<v8_primitive::String> {
        Ptr::to(&mut v8_primitive::String::new_from_utf8(self.v8_isolate(), string, NewStringType::Normal, -1))
            .to_local_checked()
    }

    #[inline]
    pub unsafe fn empty_message_queues(&self) {
        while pump_message_loop(V8::get_current_platform(), self.v8_isolate(), MessageLoopBehavior::DoNotWait) {}
    }

    #[inline]
    pub unsafe fn run_js_context_string(
        &self,
        context: Local<Context>,
        source: Local<v8_primitive::String>,
    ) -> Local<Value> {
        Ptr::to(&mut Self::try_run_js_context(context, source)).to_local_checked()
    }
}

impl<T: Copy, const N: u32> WithIsolateScopeMixin<WithIsolateMixin<T, N>> {
    #[inline]
    pub unsafe fn i_isolate(&self) -> Ptr<isolate::Isolate> { self.v8_isolate().cast() }

    #[inline]
    pub unsafe fn run_js(&self, source: Ptr<i8>) -> Local<Value> {
        self.run_js_string(
            Ptr::to(&mut v8_primitive::String::new_from_utf8(self.v8_isolate(), source, NewStringType::Normal, -1))
                .to_local_checked(),
        )
    }

    #[inline]
    pub unsafe fn try_run_js_isolate(isolate: Ptr<Isolate>, source: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        let context = isolate.get_current_context();
        Self::try_run_js_context(context, source)
    }

    #[inline]
    pub unsafe fn try_run_js_context(
        context: Local<Context>,
        source: Local<v8_primitive::String>,
    ) -> MaybeLocal<Value> {
        let script = Ptr::to(&mut Script::compile(context, source, Ptr::null())).to_local_checked();
        script.run(context)
    }

    #[inline]
    pub unsafe fn run_js_string(&self, source: Local<v8_primitive::String>) -> Local<Value> {
        Ptr::to(&mut self.try_run_js_string(source)).to_local_checked()
    }

    #[inline]
    pub unsafe fn try_run_js_string(&self, source: Local<v8_primitive::String>) -> MaybeLocal<Value> {
        Self::try_run_js_isolate(self.v8_isolate(), source)
    }
}

impl<T: Copy>
    WithIsolateScopeMixin<WithIsolateMixin<WithDefaultPlatformMixin<T>, { CountersMode::NoCounters as u32 }>>
{
    #[inline]
    pub unsafe fn invoke_major_gc(&self, isolate: Ptr<isolate::Isolate>) {
        let iso: Ptr<isolate::Isolate> = if !isolate.is_null() { isolate } else { self.i_isolate() };
        iso.heap_mut().collect_garbage(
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
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_isolate_mixin_enable_counters() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_isolate_mixin_enable_counters();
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

pub type TestWithIsolateVtable =
    WithIsolateScopeMixinVtable<WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>>;

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_NO_COUNTERS_VTABLE: rt::Const<(
    rt::VTable<TestWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithIsolateVtable {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_isolate_mixin_no_counters() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_isolate_mixin_no_counters();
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

pub type WithIsolateScopeMixinVtableCompileType = WithIsolateScopeMixinVtable<
    WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>,
>;

pub static WITH_ISOLATE_SCOPE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixinVtableCompileType>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithIsolateScopeMixinVtableCompileType {
            destroy: |p0| unsafe { (*p0).destroy_compile_type() },
            delete: |p0| unsafe {
                (*p0).destroy_compile_type();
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface)
            as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                    .cast::<WithIsolateScopeMixinCompileType>()
                    .destroy_compile_type()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                    .cast::<WithIsolateScopeMixinCompileType>()
                    .destroy_compile_type();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(WithIsolateScopeMixinCompileType, base.base.base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_module_feature_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_module_feature_flags_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_js_shared_memory_with_platform() },
        delete: |p0| unsafe {
            (*p0).destroy_test_js_shared_memory_with_platform();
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
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_shadow_realm_feature_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_shadow_realm_feature_flags_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_shared_heap_empty_test_platform() },
        delete: |p0| unsafe {
            (*p0).destroy_shared_heap_empty_test_platform();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_SINGLE_THREADED_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_single_threaded_default_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_single_threaded_default_platform_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_mock_platform_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap();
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
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtableTest {
        destroy: |p0| unsafe { (*p0).destroy_test_with_small_heap_flags_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_small_heap_flags_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_stress_compaction() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_stress_compaction();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_memory_reducer_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_memory_reducer_mock_platform_mixin();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(
        rt::VTable<
            WithIsolateScopeMixinVtable<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap();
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
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<
            unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
            { CountersMode::NoCounters as u32 },
        >,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_MOCK_PLATFORM_MIXIN_2_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<
            WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<wasm_metrics_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut wasm_metrics_unittest::WithMockPlatformMixin).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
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
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<streaming_compilation_unittest::WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_mock_platform_mixin();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe {
            Ptr::new(p0 as *mut streaming_compilation_unittest::WithMockPlatformMixin).tear_down()
        },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_ISOLATE_SCOPE_MIXIN_WASM_UNINITIALIZED_TEST_BASE_WITH_ISOLATE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateScopeMixinVtable<WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>>,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithIsolateScopeMixinVtable::<
        WithIsolateMixin<WasmUninitializedTestBase, { CountersMode::NoCounters as u32 }>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_wasm_uninitialized_test_base_with_isolate_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_wasm_uninitialized_test_base_with_isolate_mixin();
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
pub struct WithContextMixin<TMixin> {
    pub base: TMixin,
    pub context: Global<Context>,
}

rt::derives!([TMixin: Copy] WithContextMixin<TMixin>, base: TMixin);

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
    pub unsafe fn construct_test_with_platform_with_isolate_mixin(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::construct_test_with_platform_with_isolate_mixin_enable_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            self.v8_isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(self.v8_isolate(), context.p());
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_isolate_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE));
        self.context.get(self.v8_isolate()).exit();
        self.context.reset();
        self.context.destroy();
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::destroy_test_with_platform_with_isolate_mixin_enable_counters(self);
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_isolate_scope_mixin(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_isolate_scope_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE));
        self.context
            .get(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self);
    }
}

impl WithContextMixin<WithIsolateScopeMixinCompileType> {
    #[inline]
    pub unsafe fn construct_compile_type(&self) {
        WithIsolateScopeMixinCompileType::construct_compile_type(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.m().context = Global::<Context>::new();
        let context =
            Context::make(
                WithIsolateMixin::<
                    WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                    { CountersMode::NoCounters as u32 },
                >::v8_isolate(self),
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
        context.enter();
        self.context.reset_with_isolate(WithIsolateMixin::<WithDefaultPlatformMixin<TestWithParam<CompileType>>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), context.p());
    }

    #[inline]
    pub unsafe fn destroy_compile_type(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.context
            .get(WithIsolateMixin::<
                WithDefaultPlatformMixin<TestWithParam<CompileType>>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithIsolateScopeMixinCompileType::destroy_compile_type(self);
    }
}

impl TestJSSharedMemoryWithContext {
    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_js_shared_memory_with_platform(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
        self.context
            .get(WithIsolateMixin::<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::destroy_test_js_shared_memory_with_platform(self);
    }
}

impl TestShadowRealmWithContext {
    #[inline]
    pub unsafe fn construct_test(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::construct_test_with_shadow_realm_feature_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_VTABLE));
        self.context
            .get(WithIsolateMixin::<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
                { CountersMode::NoCounters as u32 },
            >,
        >::destroy_test_with_shadow_realm_feature_flags_mixin(self);
    }

    #[inline]
    pub unsafe fn v8_context_test(&self) -> Local<Context> {
        self.context.get(WithIsolateMixin::<
            WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self))
    }
}

impl WithContextMixin<WithFinalizationRegistryMixin> {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_finalization_registry_mixin(&self) {
        WithFinalizationRegistryMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_with_finalization_registry_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE));
        self.context
            .get(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithFinalizationRegistryMixin::destroy(self);
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithHeapInternalsWithCppHeapWithCustomSpace::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
        self.context
            .get(WithIsolateMixin::<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithHeapInternalsWithCppHeapWithCustomSpace::destroy(self);
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn construct_test_with_heap_internals(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_heap_internals(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE));
        self.context
            .get(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ))
            .exit();
        self.context.reset();
        self.context.destroy();
        TestWithHeapInternals::destroy(self);
    }

    #[inline]
    pub unsafe fn context_test_with_heap_internals(&self) -> Local<Context> {
        self.v8_context_test_with_heap_internals()
    }

    #[inline]
    pub unsafe fn v8_context_test_with_heap_internals(&self) -> Local<Context> {
        self.context.get(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        )
    }

    #[inline]
    pub unsafe fn set_global_property_test_with_heap_internals(&self, name: Ptr<i8>, value: Local<Value>) {
        check!(
            Ptr::to(&mut self.v8_context_test_with_heap_internals().global().set(
                self.v8_context_test_with_heap_internals(),
                Local::from_local(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::new_string(self, name)),
                value
            ))
            .from_just_move(),
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

impl WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>> {
    #[inline]
    pub unsafe fn construct_with_default_platform_mixin_with_stress_compaction(&self) {
        WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                self,
            ),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_default_platform_mixin_with_stress_compaction(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE));
        self.context
            .get(
                WithIsolateMixin::<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            )
            .exit();
        self.context.reset();
        self.context.destroy();
        WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::destroy(self);
    }
}

impl WithContextMixin<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>> {
    #[inline]
    pub unsafe fn construct_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(&self) {
        WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE
        ));
        self.m().context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), Ptr::null(), MaybeLocal::new(), MaybeLocal::new(), DeserializeInternalFieldsCallback::new(None, Ptr::null()), Ptr::null(), DeserializeContextDataCallback::new(None, Ptr::null()), DeserializeAPIWrapperCallback::new(None, Ptr::null()));
        context.enter();
        self.context.reset_with_isolate(WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::v8_isolate(self), context.p());
    }

    #[inline]
    pub unsafe fn destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE
        ));
        self.context.get(WithIsolateMixin::<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).exit();
        self.context.reset();
        self.context.destroy();
        WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::destroy(self);
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.m().context = Global::<Context>::new();
        let context = Context::make(WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(self), Ptr::null(), MaybeLocal::new(), MaybeLocal::new(), DeserializeInternalFieldsCallback::new(None, Ptr::null()), Ptr::null(), DeserializeContextDataCallback::new(None, Ptr::null()), DeserializeAPIWrapperCallback::new(None, Ptr::null()));
        context.enter();
        self.context.reset_with_isolate(WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(self), context.p());
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
        self.context.get(WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>::v8_isolate(self)).exit();
        self.context.reset();
        self.context.destroy();
        WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::destroy(self);
    }
}

impl WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2> {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithHeapInternalsWithCppHeapWithCustomSpace_2::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
        self.context
            .get(WithIsolateMixin::<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        WithHeapInternalsWithCppHeapWithCustomSpace_2::destroy(self);
    }
}

impl WithContextMixin<TestWithIsolateAndZone> {
    #[inline]
    pub unsafe fn construct_test_with_isolate_and_zone(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE));
        self.m().context = Global::<Context>::new();
        let context = Context::make(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        context.enter();
        self.context.reset_with_isolate(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            context.p(),
        );
    }

    #[inline]
    pub unsafe fn destroy_test_with_isolate_and_zone(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE));
        self.context
            .get(WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self))
            .exit();
        self.context.reset();
        self.context.destroy();
        TestWithIsolateAndZone::destroy(self);
    }
}

impl<TMixin: Copy> WithContextMixin<TMixin> {
    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.v8_context() }

    #[inline]
    pub unsafe fn v8_context(&self) -> Local<Context> {
        self.context.get(
            self.p().cast::<WithIsolateMixin<TestWithPlatform, { CountersMode::NoCounters as u32 }>>().v8_isolate(),
        )
    }

    #[inline]
    pub unsafe fn set_global_property(&self, name: Ptr<i8>, value: Local<Value>) {
        check!(
            Ptr::to(&mut self.v8_context().global().set(
                self.v8_context(),
                Local::from_local(self.p().cast::<TestWithIsolate>().new_string(name)),
                value
            ))
            .from_just_move(),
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
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_isolate_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_isolate_mixin();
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

pub type TestWithContextVtable = WithContextMixinVtable<TestWithIsolate>;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<TestWithContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithContextVtable {
        destroy: |p0| unsafe { (*p0).destroy_test_with_isolate_with_isolate_scope_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_isolate_with_isolate_scope_mixin();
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

pub static WITH_CONTEXT_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithIsolateScopeMixinCompileType>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithContextMixinVtable::<WithIsolateScopeMixinCompileType> {
            destroy: |p0| unsafe { (*p0).destroy_compile_type() },
            delete: |p0| unsafe {
                (*p0).destroy_compile_type();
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithContextMixin<WithIsolateScopeMixinCompileType>,
            base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithContextMixin<WithIsolateScopeMixinCompileType>,
                        base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WithContextMixin<WithIsolateScopeMixinCompileType>>()
                    .destroy_compile_type()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithContextMixin<WithIsolateScopeMixinCompileType>,
                        base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WithContextMixin<WithIsolateScopeMixinCompileType>>()
                    .destroy_compile_type();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithContextMixin<WithIsolateScopeMixinCompileType>,
                            base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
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
    type_info: ptr::null(),
    slots: TestJSSharedMemoryWithContextVtable {
        destroy: |p0| unsafe { (*p0).destroy_test_js_shared_memory_with_platform() },
        delete: |p0| unsafe {
            (*p0).destroy_test_js_shared_memory_with_platform();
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
        type_info: ptr::null(),
        slots: TestShadowRealmWithContextVtable {
            destroy: |p0| unsafe { (*p0).destroy_test() },
            delete: |p0| unsafe {
                (*p0).destroy_test();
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

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithFinalizationRegistryMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithFinalizationRegistryMixin> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_isolate_with_finalization_registry_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_isolate_with_finalization_registry_mixin();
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

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithCustomSpace>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithCustomSpace> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub type TestWithHeapInternalsAndContextVtable = WithContextMixinVtable<TestWithHeapInternals>;

pub static WITH_CONTEXT_MIXIN_TEST_WITH_HEAP_INTERNALS_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapInternalsAndContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithHeapInternalsAndContextVtable {
        destroy: |p0| unsafe { (*p0).destroy_test_with_heap_internals() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_heap_internals();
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

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithHeapInternals<WithInternalIsolateMixinWithStressCompaction>> {
        destroy: |p0| unsafe { (*p0).destroy_with_default_platform_mixin_with_stress_compaction() },
        delete: |p0| unsafe {
            (*p0).destroy_with_default_platform_mixin_with_stress_compaction();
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

pub static WITH_CONTEXT_MIXIN_WITH_DEFAULT_PLATFORM_MIXIN_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>> {
        destroy: |p0| unsafe { (*p0).destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin() },
        delete: |p0| unsafe {
            (*p0).destroy_with_default_platform_mixin_with_memory_reducer_mock_platform_mixin();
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

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE: rt::Const<
    (rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap();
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

pub static WITH_CONTEXT_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<WithHeapInternalsWithCppHeapWithCustomSpace_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<WithHeapInternalsWithCppHeapWithCustomSpace_2> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_platform_with_cpp_heap_with_custom_space();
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

pub static WITH_CONTEXT_MIXIN_TEST_WITH_ISOLATE_AND_ZONE_VTABLE: rt::Const<(
    rt::VTable<WithContextMixinVtable<TestWithIsolateAndZone>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithContextMixinVtable::<TestWithIsolateAndZone> {
        destroy: |p0| unsafe { (*p0).destroy_test_with_isolate_and_zone() },
        delete: |p0| unsafe {
            (*p0).destroy_test_with_isolate_and_zone();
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

rt::forward!(WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>> as Destroy_2: destroy(&self) = Self::destroy_test_with_platform_with_isolate_mixin);
rt::forward!(TestWithContext as Destroy_2: destroy(&self) = Self::destroy_test_with_isolate_with_isolate_scope_mixin);
rt::forward!(WithContextMixin<WithIsolateScopeMixinCompileType> as Destroy_2: destroy(&self) = Self::destroy_compile_type);
rt::forward!(TestJSSharedMemoryWithContext as Destroy_2: destroy(&self) = Self::destroy_test_js_shared_memory_with_platform);
rt::forward!(WithContextMixin<WithFinalizationRegistryMixin> as Destroy_2: destroy(&self) = Self::destroy_test_with_isolate_with_finalization_registry_mixin);
rt::forward!(WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace> as unified_heap_utils::Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_custom_space);
rt::forward!(TestWithHeapInternalsAndContext as unified_heap_utils::Destroy: destroy(&self) = Self::destroy_test_with_heap_internals);
rt::forward!(WithContextMixin<WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap> as unified_heap_utils::Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap);
rt::forward!(WithContextMixin<WithHeapInternalsWithCppHeapWithCustomSpace_2> as unified_heap_utils::Destroy: destroy(&self) = Self::destroy_test_with_platform_with_cpp_heap_with_custom_space);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

rt::derives!(PrintExtension, base: Extension);

impl PrintExtension {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<PrintExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }
}

pub static PRINT_EXTENSION_NAME: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"v8/print".as_ptr()));

impl PrintExtension {
    #[inline]
    pub unsafe fn construct(&self) {
        Extension::construct(self, *PRINT_EXTENSION_NAME.p(), c"native function print();".p(), 0, Ptr::null(), -1);
        self.m().vptr = Ptr::new(rt::table!(PRINT_EXTENSION_VTABLE));
    }

    #[inline]
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        name: Local<v8_primitive::String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::print_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn print(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
        let mut i: i32 = 0;
        while i < info.length() {
            {
                if i != 0 {
                    rt::printf(c" ".p(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(info.get_isolate()));
                rt::object!(str_ = Utf8Value::construct(info.get_isolate(), info.index(i)));
                if (*str_).deref_mut().is_null() {
                    return;
                }
                rt::printf(c"%s".p(), rt::va!((*str_).deref_mut()));
            }
            i += 1;
        }
        rt::printf(c"\n".p(), rt::va!());
    }

    pub unsafe fn print_plain(p0: *const FunctionCallbackInfo<Value>) { Self::print(Ptr::new(p0)) }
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
    type_info: ptr::null(),
    slots: PrintExtensionVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_native_function_template: |p0, p1, p2| unsafe {
            (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
        },
    },
},));

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task: Ptr<ScriptStreamingTask>,
}

rt::derives!(StreamerThread, base: Thread);

impl StreamerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn start_thread_for_task_and_join(task: Ptr<ScriptStreamingTask>) {
        rt::object!(thread = Self::construct(task));
        check!(thread.start(), c"thread.Start()");
        thread.join();
    }

    #[inline]
    pub unsafe fn construct(&self, task: Ptr<ScriptStreamingTask>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::new()));
        self.m().vptr = Ptr::new(rt::table!(STREAMER_THREAD_VTABLE));
        self.m().task = task;
    }

    #[inline]
    pub unsafe fn run(&self) { self.task.run(); }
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
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::destroy(&*this) }
}

pub static STREAMER_THREAD_VTABLE: rt::Const<(rt::VTable<StreamerThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StreamerThreadVtable {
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

#[inline]
pub unsafe fn try_run_js(isolate: Ptr<Isolate>, context: Local<Context>, source: Ptr<i8>) -> MaybeLocal<Value> {
    TestWithIsolate::try_run_js_isolate_context(isolate, context, source)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOneByteResource {
    pub base: ExternalOneByteStringResource,
    pub data: Ptr<i8>,
}

rt::derives!(StaticOneByteResource, base: ExternalOneByteStringResource);

impl StaticOneByteResource {
    #[inline]
    pub unsafe fn new(data: Ptr<i8>) -> Self {
        let mut this = Self { base: ExternalOneByteStringResource::new(), data };
        this.vptr = Ptr::new(rt::table!(STATIC_ONE_BYTE_RESOURCE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ExternalOneByteStringResource::destroy(self); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { rt::strlen(self.data) }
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
        type_info: ptr::null(),
        slots: StaticOneByteResourceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
            unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
            estimate_memory_usage: |p0| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage()
            },
            estimate_shared_memory_usage: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
            },
            dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
            lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
            unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
            data: |p0| unsafe { (*p0).data().raw() as *const i8 },
            length: |p0| unsafe { (*p0).length() },
        },
    },));

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin<TMixin> {
    pub base: TMixin,
}

rt::derives!([TMixin: Copy] WithInternalIsolateMixin<TMixin>, base: TMixin);

pub type TestWithNativeContextAndCounters = WithInternalIsolateMixin<
    WithContextMixin<
        WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
    >,
>;

impl<T: Copy> WithInternalIsolateMixin<WithContextMixin<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WithContextMixin<T>: Destroy_2,
    {
        <WithContextMixin<T> as Destroy_2>::destroy(self);
    }

    #[inline]
    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        DirectHandle::from_handle(self.isolate().native_context())
    }

    #[inline]
    pub unsafe fn run_js_js_function(&self, source: Ptr<i8>) -> Handle_2<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js(&self, source: Ptr<i8>) -> Handle<Object> {
        cast::<Object, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }
}

pub type TestWithNativeContext = WithInternalIsolateMixin<TestWithContext>;

pub type TestJSSharedMemoryWithNativeContext = WithInternalIsolateMixin<TestJSSharedMemoryWithContext>;

pub type InternalTestWithIsolate = WithInternalIsolateMixin<TestWithIsolate>;

impl<T: Copy>
    WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>: Destroy,
    {
        <WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>> as Destroy>::destroy(self);
    }
}

pub type TestJSSharedMemoryWithIsolate = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

pub type WithInternalIsolateMixinWithCppHeap = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>,
>;

pub type WithInternalIsolateMixinWithStressCompaction = WithInternalIsolateMixin<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
>;

pub type WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin = WithInternalIsolateMixin<
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
>;

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_isolate_mixin(&self) {
        WithContextMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>,
        >::construct_test_with_platform_with_isolate_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_ISOLATE_MIXIN_VTABLE));
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_isolate_mixin(&self) -> Ptr<isolate::Isolate> {
        WithIsolateScopeMixin::<WithIsolateMixin<TestWithPlatform, { CountersMode::EnableCounters as u32 }>>::i_isolate(
            self,
        )
    }

    #[inline]
    pub unsafe fn run_js_object(&self, source: Ptr<i8>) -> Handle<Object> {
        cast::<Object, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::EnableCounters as u32 }>(source),
        )
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn construct_test_with_context(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE));
    }

    #[inline]
    pub unsafe fn run_js_heap_object(&self, source: Ptr<i8>) -> Handle_2<HeapObject> {
        cast::<HeapObject, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_object(&self, source: Ptr<i8>) -> Handle_2<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_regexp(&self, source: Ptr<i8>) -> Handle_2<JSRegExp> {
        cast::<JSRegExp, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_smi(&self, source: Ptr<i8>) -> Handle<Smi> {
        cast::<Smi, Object, _, _>(self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source))
    }

    #[inline]
    pub unsafe fn run_js_string(&self, source: Ptr<i8>) -> Handle_2<String> {
        cast::<String, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_external_one_byte_string_resource(
        &self,
        source: Ptr<ExternalOneByteStringResource>,
    ) -> DirectHandle<JSFunction> {
        DirectHandle::from_handle(cast::<JSFunction, Object, _, Handle_2<JSFunction>>(
            self.run_js_internal_external_one_byte_string_resource(source),
        ))
    }

    #[inline]
    pub unsafe fn run_js_internal_external_one_byte_string_resource(
        &self,
        source: Ptr<ExternalOneByteStringResource>,
    ) -> Handle<Object> {
        Utils::open_handle_data(TestWithIsolate::run_js_external_one_byte_string_resource(self, source).deref().cast())
    }
}

impl WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>> {
    #[inline]
    pub unsafe fn construct_compile_type(&self) {
        WithContextMixin::<WithIsolateScopeMixinCompileType>::construct_compile_type(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn isolate_compile_type(&self) -> Ptr<isolate::Isolate> { self.i_isolate() }
}

impl TestJSSharedMemoryWithNativeContext {
    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_context(&self) {
        TestJSSharedMemoryWithContext::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE));
    }
}

impl WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin>> {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_finalization_registry_mixin(&self) {
        WithContextMixin::<WithFinalizationRegistryMixin>::construct_test_with_isolate_with_finalization_registry_mixin(
            self,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE));
    }

    #[inline]
    pub unsafe fn run_js_js_array(&self, source: Ptr<i8>) -> Handle_2<JSArray> {
        cast::<JSArray, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_bound_function(&self, source: Ptr<i8>) -> Handle_2<JSBoundFunction> {
        cast::<JSBoundFunction, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_promise(&self, source: Ptr<i8>) -> Handle_2<JSPromise> {
        cast::<JSPromise, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_proxy(&self, source: Ptr<i8>) -> Handle_2<JSProxy> {
        cast::<JSProxy, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(&self, source: Ptr<i8>) -> Handle_2<JSReceiver> {
        cast::<JSReceiver, Object, _, _>(
            self.run_js_internal::<TestWithPlatform, { CountersMode::NoCounters as u32 }>(source),
        )
    }
}

impl InternalTestWithIsolate {
    #[inline]
    pub unsafe fn construct_test_with_isolate_with_isolate_scope_mixin(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE));
    }
}

impl TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn construct_test_js_shared_memory_with_platform(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE));
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    >
{
    #[inline]
    pub unsafe fn construct_shared_heap_empty_test_platform(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>::construct_shared_heap_empty_test_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE));
    }
}

impl
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >
{
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space(&self) -> Ptr<isolate::Isolate> {
        self.i_isolate()
    }
}

impl WithInternalIsolateMixinWithCppHeap {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_cpp_heap(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_cpp_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
    }

    #[inline]
    pub unsafe fn factory_test_with_platform(&self) -> Ptr<Factory> {
        self.isolate_test_with_platform_with_cpp_heap().factory()
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap(&self) -> Ptr<isolate::Isolate> {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self)
    }

    #[inline]
    pub unsafe fn native_context(&self) -> DirectHandle<NativeContext> {
        DirectHandle::from_handle(self.isolate_test_with_platform_with_cpp_heap().native_context())
    }

    #[inline]
    pub unsafe fn run_js(&self, source: Ptr<i8>) -> Handle_2<HeapObject> {
        cast::<HeapObject, Object, _, _>(
            self.run_js_internal::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_function(&self, source: Ptr<i8>) -> Handle_2<JSFunction> {
        cast::<JSFunction, Object, _, _>(
            self.run_js_internal::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_object(&self, source: Ptr<i8>) -> Handle_2<JSObject> {
        cast::<JSObject, Object, _, _>(
            self.run_js_internal::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_js_receiver(&self, source: Ptr<i8>) -> Handle_2<JSReceiver> {
        cast::<JSReceiver, Object, _, _>(
            self.run_js_internal::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_object(&self, source: Ptr<i8>) -> Handle<Object> {
        cast::<Object, Object, _, _>(
            self.run_js_internal::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>(source),
        )
    }

    #[inline]
    pub unsafe fn run_js_internal_context(&self, context: Local<Context>, source: Ptr<i8>) -> Handle<Object> {
        Utils::open_handle_data(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::run_js_context(self, context, source).deref().cast())
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixinTest> {
    #[inline]
    pub unsafe fn construct_test(&self) {
        WithIsolateScopeMixinTest::construct_test_with_small_heap_flags_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE));
    }
}

impl WithInternalIsolateMixinWithStressCompaction {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_stress_compaction(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_stress_compaction(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
    }
}

impl WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin {
    #[inline]
    pub unsafe fn construct_test_with_platform_with_memory_reducer_mock_platform_mixin(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE
        ));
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
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
        &self,
    ) -> Ptr<isolate::Isolate> {
        self.i_isolate()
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
    pub unsafe fn construct_test_with_platform_with_cpp_heap_with_custom_space(&self) {
        WithIsolateScopeMixin::<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn isolate_test_with_platform_with_cpp_heap_with_custom_space(&self) -> Ptr<isolate::Isolate> {
        self.i_isolate()
    }
}

impl<TMixin: Copy> WithInternalIsolateMixin<TMixin> {
    #[inline]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate().factory() }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<isolate::Isolate> { self.p().cast::<TestWithIsolate>().i_isolate() }

    #[inline]
    pub unsafe fn run_js_internal<T: Copy, const N: u32>(&self, source: Ptr<i8>) -> Handle<Object> {
        Utils::open_handle_data(
            self.p().cast::<WithIsolateScopeMixin<WithIsolateMixin<T, N>>>().run_js(source).deref().cast(),
        )
    }

    #[inline]
    pub unsafe fn random_number_generator(&self) -> Ptr<RandomNumberGenerator> {
        self.isolate().random_number_generator()
    }
}

impl WithInternalIsolateMixinWithCppHeap {
    #[inline]
    pub unsafe fn run_js_context<T_2: Copy, T: Copy>(&self, context: Local<Context>, source: Ptr<i8>) -> T
    where
        T: New,
    {
        cast::<T_2, Object, _, _>(self.run_js_internal_context(context, source))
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
    type_info: ptr::null(),
    slots: TestWithNativeContextAndCountersVtable {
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

pub type TestWithNativeContextVtable = WithInternalIsolateMixinVtable<TestWithContext>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_CONTEXT_VTABLE: rt::Const<(rt::VTable<TestWithNativeContextVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithNativeContextVtable {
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

pub static WITH_INTERNAL_ISOLATE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtable<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithInternalIsolateMixinVtable::<WithContextMixin<WithIsolateScopeMixinCompileType>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
            base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                        base.base.base.base.base.base_with_param_interface
                    ))
                    .cast::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>,
                            base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TestJSSharedMemoryWithNativeContextVtable = WithInternalIsolateMixinVtable<TestJSSharedMemoryWithContext>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithNativeContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestJSSharedMemoryWithNativeContextVtable {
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

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_FINALIZATION_REGISTRY_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtable<WithContextMixin<WithFinalizationRegistryMixin>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<WithContextMixin<WithFinalizationRegistryMixin>> {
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

pub type InternalTestWithIsolateVtable = WithInternalIsolateMixinVtable<TestWithIsolate>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_ISOLATE_WITH_ISOLATE_SCOPE_MIXIN_VTABLE: rt::Const<(
    rt::VTable<InternalTestWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InternalTestWithIsolateVtable {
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

pub type TestJSSharedMemoryWithIsolateVtable = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<TestJSSharedMemoryWithPlatform, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_JS_SHARED_MEMORY_WITH_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithIsolateVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestJSSharedMemoryWithIsolateVtable {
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

pub static WITH_INTERNAL_ISOLATE_MIXIN_SHARED_HEAP_EMPTY_TEST_PLATFORM_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixinVtable<
            WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<SharedHeapEmptyTestPlatform, { CountersMode::NoCounters as u32 }>>,
    > {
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

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<
        WithInternalIsolateMixinVtable<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    > {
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

pub type WithInternalIsolateMixinVtableWithCppHeap = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableWithCppHeap>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtableWithCppHeap {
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

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtable<WithIsolateScopeMixinTest>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<WithIsolateScopeMixinTest> {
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

pub type WithInternalIsolateMixinVtableWithStressCompaction = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<WithStressCompaction>, { CountersMode::NoCounters as u32 }>>,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableWithStressCompaction>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtableWithStressCompaction {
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

pub type WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin = WithInternalIsolateMixinVtable<
    WithIsolateScopeMixin<
        WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin>, { CountersMode::NoCounters as u32 }>,
    >,
>;

pub static WITH_INTERNAL_ISOLATE_MIXIN_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtableWithMemoryReducerMockPlatformMixin {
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
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    > {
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
    type_info: ptr::null(),
    slots: WithInternalIsolateMixinVtable::<
        WithIsolateScopeMixin<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    > {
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

rt::forward!(WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>> as unified_heap_utils::Isolate: isolate(&self) -> Ptr<isolate::Isolate> = Self::isolate_test_with_platform_with_cpp_heap_with_custom_space);
rt::forward!(WithInternalIsolateMixinWithCppHeap as unified_heap_utils::Isolate: isolate(&self) -> Ptr<isolate::Isolate> = Self::isolate_test_with_platform_with_cpp_heap);
rt::forward!(WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>> as unified_heap_utils::Isolate: isolate(&self) -> Ptr<isolate::Isolate> = Self::isolate_test_with_platform_with_cpp_heap_with_custom_space);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin<TMixin> {
    pub base: TMixin,
    pub allocator: AccountingAllocator,
    pub zone: Zone,
}

rt::derives!([TMixin: Copy] WithZoneMixin<TMixin>, base: TMixin);

pub type TestWithContextAndZone = WithZoneMixin<TestWithContext>;

impl TestWithContextAndZone {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE));
        self.zone.destroy();
        self.allocator.destroy();
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_CONTEXT_VTABLE));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

pub type TestWithZone = WithZoneMixin<TestWithPlatform>;

impl TestWithZone {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE));
        self.zone.destroy();
        self.allocator.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixinValueType> {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1));
        self.zone.destroy();
        self.allocator.destroy();
        WithDefaultPlatformMixinValueType::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WithDefaultPlatformMixinValueType::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE, 1));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1));
        self.zone.destroy();
        self.allocator.destroy();
        WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WithDefaultPlatformMixin::<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE, 1));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE, 1));
        self.zone.destroy();
        self.allocator.destroy();
        WithDefaultPlatformMixin::<TestWithParam<AddressType>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WithDefaultPlatformMixin::<TestWithParam<AddressType>>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE, 1));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

pub type TestWithNativeContextAndZone = WithZoneMixin<TestWithNativeContext>;

impl TestWithNativeContextAndZone {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE));
        self.zone.destroy();
        self.allocator.destroy();
        TestWithNativeContext::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

impl WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.zone.destroy();
        self.allocator.destroy();
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<WithContextMixin<WithIsolateScopeMixinCompileType>>::construct_compile_type(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE, 1));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

pub type TestWithIsolateAndZone = WithZoneMixin<InternalTestWithIsolate>;

impl TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE));
        self.zone.destroy();
        self.allocator.destroy();
        InternalTestWithIsolate::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE));
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"WithZoneMixin".p());
    }
}

impl<TMixin: Copy> WithZoneMixin<TMixin> {
    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone.p() }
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
        type_info: ptr::null(),
        slots: TestWithContextAndZoneVtable {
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

pub type TestWithZoneVtable = WithZoneMixinVtable<TestWithPlatform>;

pub static WITH_ZONE_MIXIN_TEST_WITH_PLATFORM_VTABLE: rt::Const<(rt::VTable<TestWithZoneVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithZoneVtable {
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

pub static WITH_ZONE_MIXIN_VALUE_TYPE_BOOL_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixinValueType>>,
    rt::VTable<WithParamInterfaceVtable<tuple<ValueType, bool, SharedFlag>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixinValueType> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixinValueType>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<tuple<ValueType, bool, SharedFlag>> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixinValueType>,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithZoneMixin<WithDefaultPlatformMixinValueType>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixinValueType>,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithZoneMixin<WithDefaultPlatformMixinValueType>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithZoneMixin<WithDefaultPlatformMixinValueType>,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_ZONE_MIXIN_VALUE_TYPE_SHARED_FLAG_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>>,
    rt::VTable<WithParamInterfaceVtable<TupleValueTypeSharedFlagSharedFlagTag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleValueTypeSharedFlagSharedFlagTag> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>, base.base.base_with_param_interface)).cast::<WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>, base.base.base_with_param_interface)).cast::<WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>>>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithZoneMixin<
                                WithDefaultPlatformMixin<TestWithParam<TupleValueTypeSharedFlagSharedFlagTag>>,
                            >,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub static WITH_ZONE_MIXIN_ADDRESS_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithDefaultPlatformMixin<TestWithParam<AddressType>>>>,
    rt::VTable<WithParamInterfaceVtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithZoneMixinVtable::<WithDefaultPlatformMixin<TestWithParam<AddressType>>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
            base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<AddressType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(
                        WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                        base.base.base_with_param_interface
                    ))
                    .cast::<WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithZoneMixin<WithDefaultPlatformMixin<TestWithParam<AddressType>>>,
                            base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TestWithNativeContextAndZoneVtable = WithZoneMixinVtable<TestWithNativeContext>;

pub static WITH_ZONE_MIXIN_TEST_WITH_NATIVE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<TestWithNativeContextAndZoneVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithNativeContextAndZoneVtable {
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

pub static WITH_ZONE_MIXIN_COMPILE_TYPE_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixinVtable<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>>,
    rt::VTable<WithParamInterfaceVtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithZoneMixinVtable::<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>> {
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
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
            base.base.base.base.base.base.base_with_param_interface
        ) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<CompileType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>, base.base.base.base.base.base.base_with_param_interface)).cast::<WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>>().destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8).sub(offset_of!(WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>, base.base.base.base.base.base.base_with_param_interface)).cast::<WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>>().destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(
                            WithZoneMixin<WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixinCompileType>>>,
                            base.base.base.base.base.base.base_with_param_interface
                        ))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub type TestWithIsolateAndZoneVtable = WithZoneMixinVtable<InternalTestWithIsolate>;

pub static WITH_ZONE_MIXIN_TEST_WITH_ISOLATE_VTABLE: rt::Const<(rt::VTable<TestWithIsolateAndZoneVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TestWithIsolateAndZoneVtable {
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

/// For GTest.
#[inline]
pub unsafe fn print_to(o: TaggedObject, os: Ptr<ostream>) { os.shl_void(Ptr::new(o.ptr() as *mut rt::c_void)); }

#[inline]
pub unsafe fn print_to_smi(o: TaggedSmi, os: Ptr<ostream>) { os.shl_void(Ptr::new(o.ptr() as *mut rt::c_void)); }

#[inline]
pub unsafe fn ascii_to_two_byte_string(source: Ptr<i8>) -> Ptr<u16> {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i).m() = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn ascii_to_two_byte_string_u16(source: Ptr<u16>, length_out: Ptr<usize>) -> Ptr<u16> {
    let array_length = CharTraitsU16::length(source).wrapping_add(1);
    let converted = new_array::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i).m() = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out.m() = array_length.wrapping_sub(1);
    }
    converted
}

#[inline]
pub unsafe fn make_name(isolate: Ptr<isolate::Isolate>, str_: Ptr<i8>, suffix: i32) -> DirectHandle<String> {
    TestWithIsolate::make_name_isolate(isolate, str_, suffix)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTransitionsAccessor {
    pub base: TransitionsAccessor,
}

rt::derives!(TestTransitionsAccessor, base: TransitionsAccessor);

impl TestTransitionsAccessor {
    #[inline]
    pub unsafe fn new(isolate: Ptr<isolate::Isolate>, map: DirectHandle<Map>) -> Self {
        Self { base: TransitionsAccessor::new(isolate, map.deref(), false) }
    }

    /// Expose internals for tests.
    #[inline]
    pub unsafe fn is_uninitialized_encoding(&self) -> bool {
        matches!(self.encoding(), TransitionsAccessorEncoding::Uninitialized)
    }

    #[inline]
    pub unsafe fn is_weak_ref_encoding(&self) -> bool {
        matches!(self.encoding(), TransitionsAccessorEncoding::WeakRef)
    }

    #[inline]
    pub unsafe fn is_full_transition_array_encoding(&self) -> bool {
        matches!(self.encoding(), TransitionsAccessorEncoding::FullTransitionArray)
    }

    #[inline]
    pub unsafe fn capacity(&self) -> i32 { TransitionsAccessor::capacity(self) }

    #[inline]
    pub unsafe fn transitions(&self) -> Tagged<TransitionArray> { TransitionsAccessor::transitions(self) }
}

/// Helper class that allows to write tests in a slot size independent manner.
/// Use helper.slot(X) to get X'th slot identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorHelper {
    pub vector: Handle_2<FeedbackVector>,
    pub slots: vector<FeedbackSlot, allocator<FeedbackSlot>>,
}

impl FeedbackVectorHelper {
    #[inline]
    pub unsafe fn destroy(&self) { self.slots.destroy(); }

    #[inline]
    pub unsafe fn new(vector: Handle_2<FeedbackVector>) -> Self {
        let this = Self { vector, slots: vector::new() };
        let slot_count = *Ptr::to(&mut vector.length()).value_move();
        this.slots.reserve(slot_count as usize);
        let no_gc = DisallowGarbageCollection::new();
        let iter = FeedbackMetadataIterator::new_tagged(vector.metadata(), no_gc);
        while iter.has_next() {
            let slot = iter.next();
            this.slots.push_back_copy(slot);
        }
        this
    }

    #[inline]
    pub unsafe fn vector(&self) -> DirectHandle<FeedbackVector> { DirectHandle::from_handle(self.vector) }

    /// Returns slot identifier by numerical index.
    #[inline]
    pub unsafe fn slot(&self, index: i32) -> FeedbackSlot { *self.slots.index(index as usize) }

    /// Returns the number of slots in the feedback vector.
    #[inline]
    pub unsafe fn slot_count(&self) -> i32 { self.slots.size() as i32 }
}

impl rt::Destroy for FeedbackVectorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackVectorHelper) { FeedbackVectorHelper::destroy(&*this) }
}

pub unsafe fn new_feedback_vector(
    isolate: Ptr<isolate::Isolate>,
    spec_: Ptr<FeedbackVectorSpec>,
) -> Handle_2<FeedbackVector> {
    FeedbackVector::new_for_testing(isolate, spec_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeCodeEventLogger {
    pub base: CodeEventLogger,
}

rt::derives!(FakeCodeEventLogger, base: CodeEventLogger);

impl FakeCodeEventLogger {
    #[inline]
    pub unsafe fn destroy(&self) { CodeEventLogger::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(FAKE_CODE_EVENT_LOGGER_VTABLE));
    }

    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {}

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {}

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
    }

    #[inline]
    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) {}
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
        unsafe fn(*mut FakeCodeEventLogger, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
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
    unsafe fn destroy(this: *mut FakeCodeEventLogger) { FakeCodeEventLogger::destroy(&*this) }
}

pub static FAKE_CODE_EVENT_LOGGER_VTABLE: rt::Const<(rt::VTable<FakeCodeEventLoggerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FakeCodeEventLoggerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            code_create_event: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            code_create_event_2: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                    CodeTag::from_raw(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                    CodeTag::from_raw(p1),
                    Ptr::new(p2),
                    p3,
                    p4,
                    p5,
                    p6,
                )
            },
            callback_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
            },
            getter_callback_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
            },
            setter_callback_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
            },
            regexp_code_create_event: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
            bytecode_move_event: |p0, p1, p2| unsafe {
                (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            shared_function_info_move_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
            },
            native_context_move_event: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
            },
            code_moving_gc_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).code_moving_gc_event() },
            code_disable_opt_event: |p0, p1, p2| unsafe {
                (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                    rt::same_bytes(p1),
                    DeoptimizeKind::from_raw(p2),
                    p3,
                    p4,
                )
            },
            code_dependency_change_event: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
            is_listening_to_code_events: |p0| unsafe {
                Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events()
            },
            allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
            log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
                (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
            },
            log_recorded_buffer_2: |p0, p1, p2, p3| unsafe {
                (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3)
            },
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
    pub unsafe fn value_for_key(&self, ret: Ptr<string>, name: Ptr<string>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let it = self.entries.find_3(name);
        check!(!eq_hash_const_iterator(it, self.entries.end()), c"it != entries_.end()");
        check_not_null!(it.second.get(), c"(it->second.get()) != nullptr");
        *ret.m() = string::new_copy(it.second.value.p());
    }

    #[inline]
    pub unsafe fn has_key(&self, name: Ptr<string>) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        !eq_hash_const_iterator(self.entries.find_3(name), self.entries.end())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.entries.size()
    }
}

impl CrashKeyStoreEntry {
    #[inline]
    pub unsafe fn new() -> Self { Self { size: CrashKeySize::Size32, value: string::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }
}

impl CrashKeyStore {
    pub unsafe fn allocate_callback_plain(p0: *const i8, p1: i32) -> *mut rt::c_void {
        Self::allocate_callback(Ptr::new(p0), CrashKeySize::from_raw(p1)).raw()
    }

    pub unsafe fn set_callback_plain(p0: *mut rt::c_void, p1: string_view) { Self::set_callback(Ptr::new(p0), p1) }
}

impl rt::Destroy for CrashKeyStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashKeyStore) { CrashKeyStore::destroy(&*this) }
}

/// counter_lookup_callback doesn't pass through any state information about
/// the current Isolate, so we have to store the current counter map somewhere.
/// Fortunately tests run serially, so we can just store it in a static global.
pub static CURRENT_COUNTER_MAP: rt::Global<Ptr<MapI32String>> = rt::Global::new(Ptr::null());

pub static CPP_HEAP: rt::Global<unique_ptr<CppHeap, default_delete<CppHeap>>> = rt::Global::zeroed();

pub unsafe fn start_cpp_heap() {
    rt::at_exit!(CPP_HEAP.p());
}

impl IsolateWrapper {
    /// `use_statically_set_cpp_heap` exists to avoid TSAN issues, see the comment
    /// on `cpp_heap`.
    pub unsafe fn construct(&self, counters_mode: CountersMode, use_statically_set_cpp_heap: bool) {
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(
                ArrayBufferAllocator::new_default_allocator(),
            );
        self.m().counter_map = unique_ptr::<MapI32String, default_delete<MapI32String>>::new();
        check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = self.array_buffer_allocator.get();
        if use_statically_set_cpp_heap {
            create_params.m().cpp_heap = CPP_HEAP.p().release();
        }
        if matches!(counters_mode, CountersMode::EnableCounters) {
            self.counter_map.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_string()).0));
            *CURRENT_COUNTER_MAP.p().m() = self.counter_map.get();
            create_params.m().counter_lookup_callback = IsolateWrapperClosure { _empty: 0 }.to_fn();
        } else {
            create_params.m().counter_lookup_callback = IsolateWrapperClosure_2 { _empty: 0 }.to_fn();
        }
        self.m().isolate = Isolate::make(create_params);
        check_not_null!(self.isolate(), c"(isolate()) != nullptr");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapperClosure {
    pub _empty: u8,
}

impl IsolateWrapperClosure {
    #[inline]
    pub unsafe fn __invoke(name: Ptr<i8>) -> Ptr<i32> { rt::zeroed!(Self).call(name) }

    pub unsafe fn __invoke_plain(p0: *const i8) -> *mut i32 { Self::__invoke(Ptr::new(p0)).raw() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>) -> Ptr<i32> {
        check_not_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) != nullptr");
        // If the name doesn't exist in the counter map, operator[] will default
        // initialize it to zero.
        (*CURRENT_COUNTER_MAP.p())
            .index_2(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapperClosure_2 {
    pub _empty: u8,
}

impl IsolateWrapperClosure_2 {
    #[inline]
    pub unsafe fn __invoke(name: Ptr<i8>) -> Ptr<i32> { rt::zeroed!(Self).call(name) }

    pub unsafe fn __invoke_plain(p0: *const i8) -> *mut i32 { Self::__invoke(Ptr::new(p0)).raw() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, name: Ptr<i8>) -> Ptr<i32> { Ptr::null() }
}

impl IsolateWrapper {
    pub unsafe fn destroy(&self) {
        let platform = V8::get_current_platform();
        check_not_null!(platform, c"(platform) != nullptr");
        self.isolate.enter();
        while pump_message_loop(platform, self.isolate(), MessageLoopBehavior::DoNotWait) {}
        self.isolate.exit();
        self.isolate.dispose();
        if self.counter_map.to_bool() {
            check_eq!(*CURRENT_COUNTER_MAP.p(), self.counter_map.get(), c"kCurrentCounterMap == counter_map_.get()");
            *CURRENT_COUNTER_MAP.p().m() = Ptr::null();
        } else {
            check_null!(*CURRENT_COUNTER_MAP.p(), c"(kCurrentCounterMap) == nullptr");
        }
        self.counter_map.destroy::<(), (), (), ()>();
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
    }
}

pub static G_CURRENT_CRASH_KEY_STORE: rt::Global<Ptr<CrashKeyStore>> = rt::Global::new(Ptr::null());

impl CrashKeyStore {
    pub unsafe fn construct(&self) {
        self.mutex.construct();
        self.m().entries = UnorderedMapCrashKeyStoreEntry::new();
        check_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) == nullptr");
        *G_CURRENT_CRASH_KEY_STORE.p().m() = self.p();
        v8_initialization::V8::set_crash_key_callbacks(
            Some(Self::allocate_callback_plain),
            Some(Self::set_callback_plain),
        );
    }

    pub unsafe fn destroy(&self) {
        check_eq!(self.p(), *G_CURRENT_CRASH_KEY_STORE.p(), c"this == g_current_crash_key_store");
        v8_initialization::V8::set_crash_key_callbacks(None, None);
        *G_CURRENT_CRASH_KEY_STORE.p().m() = Ptr::null();
        self.entries.destroy();
        self.mutex.destroy();
    }

    pub unsafe fn allocate_callback(key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        check_not_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) != nullptr");
        (*G_CURRENT_CRASH_KEY_STORE.p()).allocate_key(key, size)
    }

    pub unsafe fn set_callback(crash_key: Ptr<rt::c_void>, value: string_view) {
        check_not_null!(*G_CURRENT_CRASH_KEY_STORE.p(), c"(g_current_crash_key_store) != nullptr");
        (*G_CURRENT_CRASH_KEY_STORE.p()).set_value(crash_key, value);
    }

    pub unsafe fn key_names(&self, ret: Ptr<UnorderedSetString>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        *ret.m() = UnorderedSetString::new();
        let _names = rt::guard(ret);
        ret.reserve(self.entries.size());
        let begin = self.entries.begin();
        let end = self.entries.end();
        while !eq_hash_const_iterator(begin, end) {
            let parts = begin.deref();
            let name = parts.first.p();
            ret.insert_copy_2(name);
            begin.inc();
        }
        core::mem::forget(_names);
    }

    pub unsafe fn allocate_key(&self, mut key: Ptr<i8>, size: CrashKeySize) -> Ptr<rt::c_void> {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let PairStringHashValueTypeHashMapIteratorBool { first: it, second: inserted } =
            self.entries.emplace_move::<Ptr<rt::c_void>, _>(key.p(), Ptr::to(&mut Ptr::null()));
        if inserted || eq_unique_ptr(it.second, Ptr::null()) {
            it.second.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<CrashKeyStoreEntry, default_delete<CrashKeyStoreEntry>>>(
                    CrashKeyStoreEntry::new(),
                ))
                .0,
            ));
        }
        let entry_ptr = it.second.get();
        entry_ptr.m().size = size;
        entry_ptr.value.clear();
        entry_ptr.cast()
    }

    pub unsafe fn set_value(&self, crash_key: Ptr<rt::c_void>, value: string_view) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let entry = crash_key.cast::<CrashKeyStoreEntry>();
        let mut found = false;
        let begin = self.entries.begin_mut();
        let end = self.entries.end_mut();
        while !eq(begin, end) {
            let parts = begin.deref();
            let entry_holder = parts.second.p();
            if entry_holder.get() == entry {
                found = true;
                break;
            }
            begin.inc();
        }
        check!(found, c"found");
        entry.value.assign_str_wrap_iter(value.begin(), value.end());
    }
}
