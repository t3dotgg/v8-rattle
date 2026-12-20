// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-utils.cc, test/unittests/test-utils.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::experimental::fuzztests::modules_fuzztest::WithModuleFeatureFlagsMixin_Test;
use crate::imports::strcmp;
use crate::include::libplatform::libplatform::{
    idle_task_support, in_process_stack_dumping, message_loop_behavior, priority_mode,
};
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_callbacks::{CrashKeySize, kNoGCCallbackFlags};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{
    Number, String__ExternalOneByteStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder, String__Utf8Value, new_string_type,
};
use crate::include::v8_script::{
    Script, ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask,
    ScriptCompiler_ScriptStreamingTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__hash_table::{__hash_const_iterator, __hash_iterator, __hash_node_e83b};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_Platform_41566,
    __Cr_unique_ptr_TracingController_f7ec3, op_eq, unique_ptr_Allocator, unique_ptr_Entry, unique_ptr_map_string_i32,
};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__utility::pair::{
    __Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair,
};
use crate::lib::__vector::vector::vector_FeedbackSlot;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::map::map_string_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{tuple_ValueType_SharedFlag, tuple_ValueType_bool_SharedFlag};
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator,
    unordered_map_string_unique_ptr_Entry,
};
use crate::lib::unordered_set::unordered_set_string;
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{DeoptimizeKind, NEW_SPACE, OLD_SPACE, garbage_collection_reason};
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag};
use crate::src::logging::log::CodeEventLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::transitions::{TransitionArray, TransitionsAccessor};
use crate::src::objects::union::JSAny;
use crate::src::utils::allocation::NewArray;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_module::AddressType;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::api::interceptor_unittest::InterceptorData;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{make_unique_Entry_0, make_unique_map_string_i32_0};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    TestWithParam_AddressType, TestWithParam_CompileType, TestWithParam_tuple_ValueType_SharedFlag,
    TestWithParam_tuple_ValueType_bool_SharedFlag,
};
use crate::test_::unittests::execution::microtask_queue_unittest::WithFinalizationRegistryMixin_TestWithIsolate;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, WithCppHeapWithCustomSpace_TestWithPlatform,
};
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction_TestWithPlatform;
use crate::test_::unittests::heap::heap_utils::{
    TestWithHeapInternals, WithCppHeap, WithHeapInternals, WithHeapInternals_c6dd, WithHeapInternals_f0e5,
};
use crate::test_::unittests::heap::memory_measurement_unittest::WithMockPlatformMixin_TestWithPlatform;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin_TestWithPlatform;
use crate::test_::unittests::heap::shared_heap_unittest::WithEmptySharedHeapFlagsMixin_Test;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin_Test;
use crate::test_::unittests::libplatform::single_threaded_default_platform_unittest::WithSingleThreadedDefaultPlatformMixin_Test;
use crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase;
use crate::test_::unittests::wasm::wasm_runner::WithWasmTrapHandlerMixin;
use crate::test_::unittests::wasm::wasm_usecounters::CompileType;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, Test_Setup_should_be_spelled_SetUp, WithParamInterface_vtable,
};

/// counter_lookup_callback doesn't pass through any state information about
/// the current Isolate, so we have to store the current counter map somewhere.
/// Fortunately tests run serially, so we can just store it in a static global.
pub static kCurrentCounterMap: rt::Global<*mut map_string_i32> =
    rt::Global::new(std::ptr::null_mut::<map_string_i32>());

pub static IsolateWrapper_cpp_heap_: rt::Global<__Cr_unique_ptr_CppHeap_ec652> = rt::Global::zeroed();

pub unsafe fn start_IsolateWrapper_cpp_heap_() {
    rt::at_exit!(IsolateWrapper_cpp_heap_.p());
}

impl IsolateWrapper {
    /// `use_statically_set_cpp_heap` exists to avoid TSAN issues, see the comment
    /// on `cpp_heap_`.
    pub unsafe fn ctor(this: *mut Self, counters_mode: CountersMode, use_statically_set_cpp_heap: bool) {
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        (*this).counter_map_ = unique_ptr_map_string_i32::new_157();
        rt::check!((*kCurrentCounterMap.p()).is_null(), V8_Fatal, c"(kCurrentCounterMap) == nullptr");
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator_.get();
        if use_statically_set_cpp_heap {
            (*create_params).cpp_heap = __Cr_unique_ptr_CppHeap_ec652::release(IsolateWrapper_cpp_heap_.p());
        }
        if counters_mode == kEnableCounters {
            unique_ptr_map_string_i32::op_assign_unique_ptr_map_string_i32_ref(
                &raw mut (*this).counter_map_,
                &mut rt::scoped(make_unique_map_string_i32_0()).0,
            );
            *kCurrentCounterMap.p() = (*this).counter_map_.get();
            (*create_params).counter_lookup_callback =
                IsolateWrapper_ctor_Lambda_46::to_fn(&IsolateWrapper_ctor_Lambda_46 { _empty: 0 });
        } else {
            (*create_params).counter_lookup_callback =
                IsolateWrapper_ctor_Lambda_53::to_fn(&IsolateWrapper_ctor_Lambda_53 { _empty: 0 });
        }
        (*this).isolate_ = Isolate::New(create_params);
        rt::check!(!Self::isolate(this).is_null(), V8_Fatal, c"(isolate()) != nullptr");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper_ctor_Lambda_46 {
    pub _empty: u8,
}

impl IsolateWrapper_ctor_Lambda_46 {
    #[inline]
    pub unsafe fn __invoke(name: *const i8) -> *mut i32 { Self::call(std::ptr::null::<Self>(), name) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> *mut i32 {
        rt::check!(!(*kCurrentCounterMap.p()).is_null(), V8_Fatal, c"(kCurrentCounterMap) != nullptr");
        // If the name doesn't exist in the counter map, operator[] will default
        // initialize it to zero.
        {
            rt::temp!(t_1, string);
            map_string_i32::__Cr_op_index_string_ref_21aa9(*kCurrentCounterMap.p(), {
                string::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
                t_1.live()
            })
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper_ctor_Lambda_53 {
    pub _empty: u8,
}

impl IsolateWrapper_ctor_Lambda_53 {
    #[inline]
    pub unsafe fn __invoke(name: *const i8) -> *mut i32 { Self::call(std::ptr::null::<Self>(), name) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const i8) -> *mut i32> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, name: *const i8) -> *mut i32 { std::ptr::null_mut::<i32>() }
}

impl IsolateWrapper {
    pub unsafe fn dtor(this: *mut Self) {
        let platform = V8::GetCurrentPlatform();
        rt::check!(!platform.is_null(), V8_Fatal, c"(platform) != nullptr");
        Isolate::Enter((*this).isolate_);
        while PumpMessageLoop(platform, Self::isolate(this), message_loop_behavior::kDoNotWait) {}
        Isolate::Exit((*this).isolate_);
        Isolate::Dispose((*this).isolate_);
        if (*this).counter_map_.to_bool() {
            let _cmp =
                base_CmpEQImpl_T_T_424_a67a9::<map_string_i32>(*kCurrentCounterMap.p(), (*this).counter_map_.get());
            rt::check!(_cmp, V8_Fatal, c"kCurrentCounterMap == counter_map_.get()");
            *kCurrentCounterMap.p() = std::ptr::null_mut::<map_string_i32>();
        } else {
            rt::check!((*kCurrentCounterMap.p()).is_null(), V8_Fatal, c"(kCurrentCounterMap) == nullptr");
        }
        unique_ptr_map_string_i32::__Cr_dtor_50239(&raw mut (*this).counter_map_);
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).array_buffer_allocator_);
    }
}

pub static g_current_crash_key_store: rt::Global<*mut CrashKeyStore> =
    rt::Global::new(std::ptr::null_mut::<CrashKeyStore>());

impl CrashKeyStore {
    pub unsafe fn ctor(this: *mut Self) {
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).entries_ = unordered_map_string_unique_ptr_Entry::new();
        rt::check!((*g_current_crash_key_store.p()).is_null(), V8_Fatal, c"(g_current_crash_key_store) == nullptr");
        *g_current_crash_key_store.p() = this;
        crate::include::v8_initialization::V8::SetCrashKeyCallbacks(
            Some(Self::AllocateCallback),
            Some(Self::SetCallback),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<Self>(this, *g_current_crash_key_store.p());
        rt::check!(_cmp, V8_Fatal, c"this == g_current_crash_key_store");
        crate::include::v8_initialization::V8::SetCrashKeyCallbacks(None, None);
        *g_current_crash_key_store.p() = std::ptr::null_mut::<Self>();
        unordered_map_string_unique_ptr_Entry::__Cr_dtor_6bde2(&raw mut (*this).entries_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    pub unsafe fn AllocateCallback(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        rt::check!(!(*g_current_crash_key_store.p()).is_null(), V8_Fatal, c"(g_current_crash_key_store) != nullptr");
        Self::AllocateKey(*g_current_crash_key_store.p(), key, size)
    }

    pub unsafe fn SetCallback(crash_key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        rt::check!(!(*g_current_crash_key_store.p()).is_null(), V8_Fatal, c"(g_current_crash_key_store) != nullptr");
        Self::SetValue(*g_current_crash_key_store.p(), crash_key, value);
    }

    pub unsafe fn KeyNames(ret: *mut unordered_set_string, this: *const Self) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        *ret = unordered_set_string::new();
        let _names = rt::guard(ret);
        unordered_set_string::reserve(ret, unordered_map_string_unique_ptr_Entry::size(&raw const (*this).entries_));
        let mut begin_1 = unordered_map_string_unique_ptr_Entry::begin_const(&raw const (*this).entries_);
        let end_1 = unordered_map_string_unique_ptr_Entry::end_const(&raw const (*this).entries_);
        while !__Cr_op_eq_T_T_7a4cb::<string, unique_ptr_Entry>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let name = __Cr_get_T_604_b0417::<string, unique_ptr_Entry>(parts);
            unordered_set_string::__Cr_insert_string_ref_26f79(ret, name);
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_e83b>>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_names);
    }

    pub unsafe fn AllocateKey(this: *mut Self, mut key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut parts = unordered_map_string_unique_ptr_Entry::emplace_i8_ptr_ref_mutrtcvoid(
            &raw mut (*this).entries_,
            &raw mut key,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let it =
            __Cr_get_T_610_8d36b::<__hash_map_iterator<__hash_iterator<*mut __hash_node_e83b>>, bool>(&raw mut parts);
        let inserted =
            __Cr_get_T_610_04e97::<__hash_map_iterator<__hash_iterator<*mut __hash_node_e83b>>, bool>(&raw mut parts);
        if *inserted
            || op_eq::<CrashKeyStore_Entry, __Cr_default_delete_b7b17<CrashKeyStore_Entry>>(
                (*(*it).op_arrow()).second,
                std::ptr::null_mut::<rt::c_void>(),
            )
        {
            unique_ptr_Entry::op_assign_unique_ptr_Entry_ref(
                &raw mut (*(*it).op_arrow()).second,
                &mut rt::scoped(make_unique_Entry_0()).0,
            );
        }
        let entry_ptr = (*(*it).op_arrow()).second.get();
        (*entry_ptr).size = size;
        string::clear(&raw mut (*entry_ptr).value);
        entry_ptr as *mut rt::c_void
    }

    pub unsafe fn SetValue(this: *mut Self, crash_key: *mut rt::c_void, value: basic_string_view<i8, char_traits_i8>) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let entry = crash_key as *mut CrashKeyStore_Entry;
        let mut found = false;
        let mut begin_1 = unordered_map_string_unique_ptr_Entry::begin(&raw mut (*this).entries_);
        let end_1 = unordered_map_string_unique_ptr_Entry::end(&raw mut (*this).entries_);
        while !__Cr_op_eq_T_T_95895::<string, unique_ptr_Entry>(begin_1, end_1) {
            let parts = begin_1.op_deref() as *const pair<string, unique_ptr_Entry>;
            let entry_holder = __Cr_get_T_604_94f2d::<string, unique_ptr_Entry>(parts);
            if (*entry_holder).get() == entry {
                found = true;
                break;
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_e83b>>::op_inc(&raw mut begin_1);
        }
        rt::check!(found, V8_Fatal, c"found");
        string::assign___wrap_iter_const_i8_ptr_0(&raw mut (*entry).value, value.begin(), value.end());
    }
}

/// This tag value has been picked arbitrarily between 0 and
/// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kTestConfigTag: u16 = 14;

/// Used for wrapping passing raw pointers to Api callbacks.
pub unsafe fn MakeData(isolate: *mut Isolate, pointer: *mut rt::c_void) -> Local<External> {
    External::New(isolate, pointer, kTestConfigTag)
}

/// Unwraps raw pointer passed to Api callbacks.
pub unsafe fn GetData_InterceptorData_a6fc(info: *const FunctionCallbackInfo<Value>) -> *mut InterceptorData {
    let data = FunctionCallbackInfo::<Value>::DataV2::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    External::Value(External::Cast(Local::<Data>::op_deref(&raw const data)), kTestConfigTag) as *mut InterceptorData
}

pub unsafe fn GetData<T: Copy, const N: u32, const M: u32>(
    info: *const PropertyCallbackInfo<T>,
) -> *mut InterceptorData {
    let data = PropertyCallbackInfo::<T>::DataV2::<N, M>(info);
    External::Value(External::Cast(Local::<Data>::op_deref(&raw const data)), kTestConfigTag) as *mut InterceptorData
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin<TMixin> {
    pub base: TMixin,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithDefaultPlatformMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithPlatform_VTABLE: rt::Const<(rt::VTable<WithDefaultPlatformMixin_vtable<Test>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_vtable::<Test> {
            destroy: WithDefaultPlatformMixin::<Test>::v8_dtor_f9578,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static WithDefaultPlatformMixin_356f_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<TestWithParam_tuple_ValueType_bool_SharedFlag>>,
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_bool_SharedFlag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_vtable::<TestWithParam_tuple_ValueType_bool_SharedFlag> {
            destroy: WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_dtor_0b68e,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_dtor_0b68e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ValueType_bool_SharedFlag> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_dtor_0b68e(
                    (p0 as *mut u8).sub(16)
                        as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>,
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_dtor_0b68e(
                    (p0 as *mut u8).sub(16)
                        as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>,
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WithDefaultPlatformMixin_cf04_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<TestWithParam_tuple_ValueType_SharedFlag>>,
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_SharedFlag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_vtable::<TestWithParam_tuple_ValueType_SharedFlag> {
            destroy: WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_dtor_fdaf3,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_dtor_fdaf3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ValueType_SharedFlag> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_dtor_fdaf3(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>,
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_dtor_fdaf3(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>,
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<TestWithParam_AddressType>>,
    rt::VTable<WithParamInterface_vtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_vtable::<TestWithParam_AddressType> {
            destroy: WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_dtor_6aea4,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_dtor_6aea4(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<AddressType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_dtor_6aea4(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_AddressType>
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_dtor_6aea4(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_AddressType>
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<TestWithParam_CompileType>>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_vtable::<TestWithParam_CompileType> {
            destroy: WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_dtor_f3b4d,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_dtor_f3b4d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_dtor_f3b4d(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_CompileType>
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_dtor_f3b4d(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin<TestWithParam_CompileType>
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<WithModuleFeatureFlagsMixin_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_vtable::<WithModuleFeatureFlagsMixin_Test> {
        destroy: WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin_Test>::v8_dtor_e2852,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin_Test>::v8_dtor_e2852(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static TestJSSharedMemoryWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<WithJSSharedMemoryFeatureFlagsMixin_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_vtable::<WithJSSharedMemoryFeatureFlagsMixin_Test> {
        destroy: WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_dtor_10a4d,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_dtor_10a4d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithDefaultPlatformMixin_4816_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<WithShadowRealmFeatureFlagsMixin_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_vtable::<WithShadowRealmFeatureFlagsMixin_Test> {
        destroy: WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin_Test>::v8_dtor_88638,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin_Test>::v8_dtor_88638(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<WithSmallHeapFlagsMixin_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_vtable::<WithSmallHeapFlagsMixin_Test> {
        destroy: WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin_Test>::v8_dtor_9bd77,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin_Test>::v8_dtor_9bd77(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static SharedHeapEmptyTestPlatform_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_vtable<WithEmptySharedHeapFlagsMixin_Test>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_vtable::<WithEmptySharedHeapFlagsMixin_Test> {
        destroy: WithDefaultPlatformMixin::<WithEmptySharedHeapFlagsMixin_Test>::v8_dtor_40958,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin::<WithEmptySharedHeapFlagsMixin_Test>::v8_dtor_40958(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithDefaultPlatformMixin<Test> {
    #[inline]
    pub unsafe fn v8_ctor_5a2f3(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_f9578(this: *mut Self) {
        (*this).base.vptr = &raw const TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn platform(this: *const Self) -> *mut Platform { (*this).platform_.get() }
}

impl WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag> {
    #[inline]
    pub unsafe fn v8_ctor_466aa(this: *mut Self) {
        TestWithParam_tuple_ValueType_bool_SharedFlag::ctor(this as *mut TestWithParam_tuple_ValueType_bool_SharedFlag);
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_356f_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_356f_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_0b68e(this: *mut Self) {
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_356f_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_356f_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        TestWithParam_tuple_ValueType_bool_SharedFlag::dtor(this as *mut TestWithParam_tuple_ValueType_bool_SharedFlag);
    }
}

impl WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag> {
    #[inline]
    pub unsafe fn v8_ctor_04764(this: *mut Self) {
        TestWithParam_tuple_ValueType_SharedFlag::ctor(this as *mut TestWithParam_tuple_ValueType_SharedFlag);
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_fdaf3(this: *mut Self) {
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        TestWithParam_tuple_ValueType_SharedFlag::dtor(this as *mut TestWithParam_tuple_ValueType_SharedFlag);
    }
}

impl WithDefaultPlatformMixin<TestWithParam_AddressType> {
    #[inline]
    pub unsafe fn v8_ctor_d01ab(this: *mut Self) {
        TestWithParam_AddressType::ctor(this as *mut TestWithParam_AddressType);
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_AddressType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_6aea4(this: *mut Self) {
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_AddressType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        TestWithParam_AddressType::dtor(this as *mut TestWithParam_AddressType);
    }
}

impl WithDefaultPlatformMixin<TestWithParam_CompileType> {
    #[inline]
    pub unsafe fn v8_ctor_1043a(this: *mut Self) {
        TestWithParam_CompileType::ctor(this as *mut TestWithParam_CompileType);
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_CompileType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_f3b4d(this: *mut Self) {
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_CompileType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        TestWithParam_CompileType::dtor(this as *mut TestWithParam_CompileType);
    }
}

impl WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin_Test> {
    #[inline]
    pub unsafe fn v8_ctor_11a81(this: *mut Self) {
        WithModuleFeatureFlagsMixin_Test::ctor(this as *mut WithModuleFeatureFlagsMixin_Test);
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_e2852(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        WithModuleFeatureFlagsMixin_Test::dtor(this as *mut WithModuleFeatureFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test> {
    #[inline]
    pub unsafe fn v8_ctor_49523(this: *mut Self) {
        WithJSSharedMemoryFeatureFlagsMixin_Test::ctor(this as *mut WithJSSharedMemoryFeatureFlagsMixin_Test);
        (*this).base.base.vptr = &raw const TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_10a4d(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        WithJSSharedMemoryFeatureFlagsMixin_Test::dtor(this as *mut WithJSSharedMemoryFeatureFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test> {
    #[inline]
    pub unsafe fn v8_ctor_84de8(this: *mut Self) {
        WithShadowRealmFeatureFlagsMixin_Test::ctor(this as *mut WithShadowRealmFeatureFlagsMixin_Test);
        (*this).base.base.vptr = &raw const WithDefaultPlatformMixin_4816_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_88638(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithDefaultPlatformMixin_4816_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        WithShadowRealmFeatureFlagsMixin_Test::dtor(this as *mut WithShadowRealmFeatureFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test> {
    #[inline]
    pub unsafe fn v8_ctor_56a7c(this: *mut Self) {
        WithSmallHeapFlagsMixin_Test::ctor(this as *mut WithSmallHeapFlagsMixin_Test);
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_9bd77(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        WithSmallHeapFlagsMixin_Test::dtor(this as *mut WithSmallHeapFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin_Test> {
    #[inline]
    pub unsafe fn v8_ctor_64484(this: *mut Self) {
        WithEmptySharedHeapFlagsMixin_Test::ctor(this as *mut WithEmptySharedHeapFlagsMixin_Test);
        (*this).base.base.vptr = &raw const SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_157();
        __Cr_unique_ptr_Platform_41566::op_assign_unique_ptr_Platform_ref(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }

    #[inline]
    pub unsafe fn v8_dtor_40958(this: *mut Self) {
        (*this).base.base.vptr = &raw const SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::__Cr_dtor_d5f60(&raw mut (*this).platform_);
        WithEmptySharedHeapFlagsMixin_Test::dtor(this as *mut WithEmptySharedHeapFlagsMixin_Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithJSSharedMemoryFeatureFlagsMixin_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithJSSharedMemoryFeatureFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test),
    pub Setup: unsafe fn(*mut WithJSSharedMemoryFeatureFlagsMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithJSSharedMemoryFeatureFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithJSSharedMemoryFeatureFlagsMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithJSSharedMemoryFeatureFlagsMixin_Test_vtable {
        destroy: WithJSSharedMemoryFeatureFlagsMixin_Test::dtor,
        delete: |p0| unsafe {
            WithJSSharedMemoryFeatureFlagsMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithJSSharedMemoryFeatureFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithJSSharedMemoryFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).shared_strings, true);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithShadowRealmFeatureFlagsMixin_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithShadowRealmFeatureFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test),
    pub Setup: unsafe fn(*mut WithShadowRealmFeatureFlagsMixin_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithShadowRealmFeatureFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithShadowRealmFeatureFlagsMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithShadowRealmFeatureFlagsMixin_Test_vtable {
        destroy: WithShadowRealmFeatureFlagsMixin_Test::dtor,
        delete: |p0| unsafe {
            WithShadowRealmFeatureFlagsMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithShadowRealmFeatureFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WithShadowRealmFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).harmony_shadow_realm, true);
    }
}

pub type CountersMode = u32;
pub const kNoCounters: CountersMode = 0;
pub const kEnableCounters: CountersMode = 1;

/// RAII-like Isolate instance wrapper.
///
/// It is the caller's responsibility to ensure that the shared Isolate outlives
/// all client Isolates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWrapper {
    pub array_buffer_allocator_: unique_ptr_Allocator,
    pub counter_map_: unique_ptr_map_string_i32,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for IsolateWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWrapper) { IsolateWrapper::dtor(this) }
}

impl IsolateWrapper {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        (*this).isolate_ as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn set_cpp_heap_for_next_isolate(mut cpp_heap: __Cr_unique_ptr_CppHeap_ec652) {
        let _cpp_heap = rt::guard(&raw mut cpp_heap);
        __Cr_unique_ptr_CppHeap_ec652::op_assign_unique_ptr_CppHeap_ref(
            IsolateWrapper_cpp_heap_.p(),
            &raw mut cpp_heap,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWithContextWrapper {
    pub isolate_wrapper_: IsolateWrapper,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
    pub context_: Local<Context>,
    pub context_scope_: Context_Scope,
}

impl rt::Destroy for IsolateWithContextWrapper {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateWithContextWrapper) { IsolateWithContextWrapper::dtor(this) }
}

impl IsolateWithContextWrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Context_Scope::dtor(&raw mut (*this).context_scope_);
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, kNoCounters, false);
        (*this).isolate_scope_ = Isolate_Scope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_));
        (*this).handle_scope_ = HandleScope::new(IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_));
        (*this).context_ = Context::New(
            IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context_Scope::ctor(&raw mut (*this).context_scope_, (*this).context_);
    }

    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        Self::v8_isolate(this) as *mut crate::src::execution::isolate::Isolate
    }
}

///
/// A set of mixins from which the test fixtures will be constructed.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin<TMixin, const kCountersMode: u32> {
    pub base: TMixin,
    pub isolate_wrapper_: IsolateWrapper,
}

pub type WithIsolateMixin_TestWithPlatform_1 = WithIsolateMixin<WithDefaultPlatformMixin<Test>, 1>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_vtable<TMixin, const kCountersMode: u32> {
    pub destroy: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>),
    pub delete: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>),
    pub SetUp: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>),
    pub TearDown: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>),
    pub TestBody: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>),
    pub Setup: unsafe fn(*mut WithIsolateMixin<TMixin, kCountersMode>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub type WithIsolateMixin_TestWithPlatform_1_vtable = WithIsolateMixin_vtable<WithDefaultPlatformMixin<Test>, 1>;

pub static WithIsolateMixin_TestWithPlatform_1_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_TestWithPlatform_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestWithPlatform_1_vtable {
        destroy: WithIsolateMixin_TestWithPlatform_1::v8_dtor_e6620,
        delete: |p0| unsafe {
            WithIsolateMixin_TestWithPlatform_1::v8_dtor_e6620(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_TestWithPlatform_1 {
    #[inline]
    pub unsafe fn v8_dtor_e6620(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_1_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn v8_ctor_c91c8(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_1_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 1, true);
    }
}

pub type WithIsolateMixin_TestWithPlatform = WithIsolateMixin<WithDefaultPlatformMixin<Test>, 0>;

pub type WithIsolateMixin_TestWithPlatform_vtable = WithIsolateMixin_vtable<WithDefaultPlatformMixin<Test>, 0>;

pub static WithIsolateMixin_TestWithPlatform_VTABLE: rt::Const<
    (rt::VTable<WithIsolateMixin_TestWithPlatform_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestWithPlatform_vtable {
        destroy: WithIsolateMixin_TestWithPlatform::v8_dtor_d5d87,
        delete: |p0| unsafe {
            WithIsolateMixin_TestWithPlatform::v8_dtor_d5d87(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_TestWithPlatform {
    #[inline]
    pub unsafe fn v8_dtor_d5d87(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn v8_ctor_cdf14(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_8a43 = WithIsolateMixin<WithDefaultPlatformMixin<TestWithParam_CompileType>, 0>;

pub type WithIsolateMixin_8a43_vtable = WithIsolateMixin_vtable<WithDefaultPlatformMixin<TestWithParam_CompileType>, 0>;

pub static WithIsolateMixin_8a43_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_8a43_vtable>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_8a43_vtable {
            destroy: WithIsolateMixin_8a43::v8_dtor_61f34,
            delete: |p0| unsafe {
                WithIsolateMixin_8a43::v8_dtor_61f34(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateMixin_8a43::v8_dtor_61f34((p0 as *mut u8).sub(16) as *mut WithIsolateMixin_8a43)
            },
            delete: |p0| unsafe {
                WithIsolateMixin_8a43::v8_dtor_61f34((p0 as *mut u8).sub(16) as *mut WithIsolateMixin_8a43);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithIsolateMixin_8a43 {
    #[inline]
    pub unsafe fn v8_dtor_61f34(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_8a43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateMixin_8a43_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_dtor_f3b4d(
            this as *mut WithDefaultPlatformMixin<TestWithParam_CompileType>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_88304(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam_CompileType>::v8_ctor_1043a(
            this as *mut WithDefaultPlatformMixin<TestWithParam_CompileType>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_8a43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateMixin_8a43_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_34c0 = WithIsolateMixin<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin_Test>, 0>;

pub type WithIsolateMixin_34c0_vtable =
    WithIsolateMixin_vtable<WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin_Test>, 0>;

pub static WithIsolateMixin_34c0_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_34c0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_34c0_vtable {
            destroy: WithIsolateMixin_34c0::v8_dtor_6cb1d,
            delete: |p0| unsafe {
                WithIsolateMixin_34c0::v8_dtor_6cb1d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_34c0 {
    #[inline]
    pub unsafe fn v8_dtor_6cb1d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_34c0_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin_Test>::v8_dtor_e2852(
            this as *mut WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_c7ceb(this: *mut Self) {
        WithDefaultPlatformMixin::<WithModuleFeatureFlagsMixin_Test>::v8_ctor_11a81(
            this as *mut WithDefaultPlatformMixin<WithModuleFeatureFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_34c0_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_TestJSSharedMemoryWithPlatform =
    WithIsolateMixin<WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>, 0>;

pub type WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable =
    WithIsolateMixin_vtable<WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>, 0>;

pub static WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable {
        destroy: WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_dtor_32c27,
        delete: |p0| unsafe {
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_dtor_32c27(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn v8_dtor_32c27(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_dtor_10a4d(
            this as *mut WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_1cffb(this: *mut Self) {
        WithDefaultPlatformMixin::<WithJSSharedMemoryFeatureFlagsMixin_Test>::v8_ctor_49523(
            this as *mut WithDefaultPlatformMixin<WithJSSharedMemoryFeatureFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_dc3d = WithIsolateMixin<WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test>, 0>;

pub type WithIsolateMixin_dc3d_vtable =
    WithIsolateMixin_vtable<WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test>, 0>;

pub static WithIsolateMixin_dc3d_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_dc3d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_dc3d_vtable {
            destroy: WithIsolateMixin_dc3d::v8_dtor_5d5ac,
            delete: |p0| unsafe {
                WithIsolateMixin_dc3d::v8_dtor_5d5ac(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_dc3d {
    #[inline]
    pub unsafe fn v8_dtor_5d5ac(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_dc3d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin_Test>::v8_dtor_88638(
            this as *mut WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_0418d(this: *mut Self) {
        WithDefaultPlatformMixin::<WithShadowRealmFeatureFlagsMixin_Test>::v8_ctor_84de8(
            this as *mut WithDefaultPlatformMixin<WithShadowRealmFeatureFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_dc3d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_SharedHeapEmptyTestPlatform =
    WithIsolateMixin<WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin_Test>, 0>;

pub type WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable =
    WithIsolateMixin_vtable<WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin_Test>, 0>;

pub static WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable {
        destroy: WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_dtor_2598b,
        delete: |p0| unsafe {
            WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_dtor_2598b(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn v8_dtor_2598b(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin::<WithEmptySharedHeapFlagsMixin_Test>::v8_dtor_40958(
            this as *mut WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_1563b(this: *mut Self) {
        WithDefaultPlatformMixin::<WithEmptySharedHeapFlagsMixin_Test>::v8_ctor_64484(
            this as *mut WithDefaultPlatformMixin<WithEmptySharedHeapFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_0c93_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_vtable<WithSingleThreadedDefaultPlatformMixin_Test, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<WithSingleThreadedDefaultPlatformMixin_Test, 0> {
        destroy: WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_dtor_568ce,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_dtor_568ce(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0> {
    #[inline]
    pub unsafe fn v8_dtor_568ce(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_0c93_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithSingleThreadedDefaultPlatformMixin_Test::dtor(this as *mut WithSingleThreadedDefaultPlatformMixin_Test);
    }

    #[inline]
    pub unsafe fn v8_ctor_25dad(this: *mut Self) {
        WithSingleThreadedDefaultPlatformMixin_Test::ctor(this as *mut WithSingleThreadedDefaultPlatformMixin_Test);
        (*this).base.base.vptr = &raw const WithIsolateMixin_0c93_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_b231_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_vtable<WithCppHeapWithCustomSpace_TestWithPlatform, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<WithCppHeapWithCustomSpace_TestWithPlatform, 0> {
        destroy: WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_addfe,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_addfe(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0> {
    #[inline]
    pub unsafe fn v8_dtor_addfe(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_b231_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeapWithCustomSpace_TestWithPlatform::dtor(this as *mut WithCppHeapWithCustomSpace_TestWithPlatform);
    }

    #[inline]
    pub unsafe fn v8_ctor_d0d42(this: *mut Self) {
        WithCppHeapWithCustomSpace_TestWithPlatform::ctor(this as *mut WithCppHeapWithCustomSpace_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_b231_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_f343_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_vtable<WithMockPlatformMixin_TestWithPlatform, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<WithMockPlatformMixin_TestWithPlatform, 0> {
        destroy: WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_dtor_af590,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_dtor_af590(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0> {
    #[inline]
    pub unsafe fn v8_dtor_af590(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f343_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithMockPlatformMixin_TestWithPlatform::dtor(this as *mut WithMockPlatformMixin_TestWithPlatform);
    }

    #[inline]
    pub unsafe fn v8_ctor_72f9d(this: *mut Self) {
        WithMockPlatformMixin_TestWithPlatform::ctor(this as *mut WithMockPlatformMixin_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f343_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_WithCppHeap_TestWithPlatform =
    WithIsolateMixin<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>;

pub type WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable =
    WithIsolateMixin_vtable<WithCppHeap<WithDefaultPlatformMixin<Test>>, 0>;

pub static WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable {
        destroy: WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_dtor_c29bf,
        delete: |p0| unsafe {
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_dtor_c29bf(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_WithCppHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn v8_dtor_c29bf(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap::<WithDefaultPlatformMixin<Test>>::internal_dtor_e3239(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_964b7(this: *mut Self) {
        WithCppHeap::<WithDefaultPlatformMixin<Test>>::internal_ctor_c1a02(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_42f9 =
    WithIsolateMixin<WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>, 0>;

pub type WithIsolateMixin_42f9_vtable =
    WithIsolateMixin_vtable<WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>, 0>;

pub static WithIsolateMixin_42f9_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_42f9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_42f9_vtable {
            destroy: WithIsolateMixin_42f9::v8_dtor_0e318,
            delete: |p0| unsafe {
                WithIsolateMixin_42f9::v8_dtor_0e318(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_42f9 {
    #[inline]
    pub unsafe fn v8_dtor_0e318(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_42f9_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>::internal_dtor_90870(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_e3d02(this: *mut Self) {
        WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>::internal_ctor_0151c(
            this as *mut WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_42f9_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_d51d = WithIsolateMixin<WithCppHeap<WithStressCompaction_TestWithPlatform>, 0>;

pub type WithIsolateMixin_d51d_vtable = WithIsolateMixin_vtable<WithCppHeap<WithStressCompaction_TestWithPlatform>, 0>;

pub static WithIsolateMixin_d51d_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_d51d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_d51d_vtable {
            destroy: WithIsolateMixin_d51d::v8_dtor_c44b2,
            delete: |p0| unsafe {
                WithIsolateMixin_d51d::v8_dtor_c44b2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_d51d {
    #[inline]
    pub unsafe fn v8_dtor_c44b2(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_d51d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap::<WithStressCompaction_TestWithPlatform>::internal_dtor_f1d21(
            this as *mut WithCppHeap<WithStressCompaction_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_a1bfe(this: *mut Self) {
        WithCppHeap::<WithStressCompaction_TestWithPlatform>::internal_ctor_db357(
            this as *mut WithCppHeap<WithStressCompaction_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_d51d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_9c72 = WithIsolateMixin<WithCppHeap<WithMemoryReducerMockPlatformMixin_TestWithPlatform>, 0>;

pub type WithIsolateMixin_9c72_vtable =
    WithIsolateMixin_vtable<WithCppHeap<WithMemoryReducerMockPlatformMixin_TestWithPlatform>, 0>;

pub static WithIsolateMixin_9c72_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_9c72_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_9c72_vtable {
            destroy: WithIsolateMixin_9c72::v8_dtor_c4141,
            delete: |p0| unsafe {
                WithIsolateMixin_9c72::v8_dtor_c4141(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_9c72 {
    #[inline]
    pub unsafe fn v8_dtor_c4141(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_9c72_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap::<WithMemoryReducerMockPlatformMixin_TestWithPlatform>::internal_dtor_50743(
            this as *mut WithCppHeap<WithMemoryReducerMockPlatformMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_912db(this: *mut Self) {
        WithCppHeap::<WithMemoryReducerMockPlatformMixin_TestWithPlatform>::internal_ctor_3fe6f(
            this as *mut WithCppHeap<WithMemoryReducerMockPlatformMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_9c72_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_2910_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_vtable<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0> {
        destroy: WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_dtor_7f319,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_dtor_7f319(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0> {
    #[inline]
    pub unsafe fn v8_dtor_7f319(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_2910_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::dtor(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_546dc(this: *mut Self) {
        WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::ctor(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_2910_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_3287_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_vtable<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithIsolateMixin_vtable::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0> { destroy: WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_ff573, delete: |p0| unsafe {
        WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_ff573(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: |p0| rt::pure_virtual(), Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
));

impl WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0> {
    #[inline]
    pub unsafe fn v8_dtor_ff573(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_3287_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform::dtor(this as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform);
    }

    #[inline]
    pub unsafe fn v8_ctor_2bd1d(this: *mut Self) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform::ctor(this as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_3287_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub static WithIsolateMixin_f8f6_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_vtable<WithMockPlatformMixin_WasmUninitializedTestBase, 0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<WithMockPlatformMixin_WasmUninitializedTestBase, 0> {
        destroy: WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_dtor_6270c,
        delete: |p0| unsafe {
            WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_dtor_6270c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
            )
        },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithIsolateMixin_e1f4_VTABLE: rt::Const<(
    rt::VTable<
        WithIsolateMixin_vtable<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >,
    >,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_vtable::<
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
        0,
    > {
        destroy: WithIsolateMixin::<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >::v8_dtor_050cb,
        delete: |p0| unsafe {
            WithIsolateMixin::<
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
                0,
            >::v8_dtor_050cb(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe {
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(p0 as *mut crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase)
        },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl
    WithIsolateMixin<
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
        0,
    >
{
    #[inline]
    pub unsafe fn v8_dtor_050cb(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_e1f4_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::dtor(this as *mut crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase);
    }

    #[inline]
    pub unsafe fn v8_ctor_a2ff1(this: *mut Self) {
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::ctor(this as *mut crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_e1f4_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0> {
    #[inline]
    pub unsafe fn v8_dtor_6270c(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f8f6_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithMockPlatformMixin_WasmUninitializedTestBase::dtor(
            this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_5204f(this: *mut Self) {
        WithMockPlatformMixin_WasmUninitializedTestBase::ctor(
            this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f8f6_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

pub type WithIsolateMixin_WasmUninitializedTestBase =
    WithIsolateMixin<WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>, 0>;

pub type WithIsolateMixin_WasmUninitializedTestBase_vtable =
    WithIsolateMixin_vtable<WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>, 0>;

pub static WithIsolateMixin_WasmUninitializedTestBase_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_WasmUninitializedTestBase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_WasmUninitializedTestBase_vtable {
        destroy: WithIsolateMixin_WasmUninitializedTestBase::v8_dtor_b69ef,
        delete: |p0| unsafe {
            WithIsolateMixin_WasmUninitializedTestBase::v8_dtor_b69ef(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateMixin_WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn v8_dtor_b69ef(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_dtor_6a151(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_b1d79(this: *mut Self) {
        WithWasmTrapHandlerMixin::<WithDefaultPlatformMixin<Test>>::wasm_ctor_2f5f6(
            this as *mut WithWasmTrapHandlerMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl<TMixin: Copy, const kCountersMode: u32> WithIsolateMixin<TMixin, kCountersMode> {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin<TMixin> {
    pub base: TMixin,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_116a_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_TestWithPlatform_1>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_TestWithPlatform_1> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform_1>::v8_dtor_75b35,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform_1>::v8_dtor_75b35(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1> {
    #[inline]
    pub unsafe fn v8_dtor_75b35(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_116a_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestWithPlatform_1::v8_dtor_e6620(this as *mut WithIsolateMixin_TestWithPlatform_1);
    }

    #[inline]
    pub unsafe fn v8_ctor_0b60a(this: *mut Self) {
        WithIsolateMixin_TestWithPlatform_1::v8_ctor_c91c8(this as *mut WithIsolateMixin_TestWithPlatform_1);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_116a_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_TestWithPlatform_1::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform_1,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_TestWithPlatform_1::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform_1,
        ));
    }
}

pub static v8_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_TestWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_TestWithPlatform> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform> {
    #[inline]
    pub unsafe fn v8_dtor_a815d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const v8_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestWithPlatform::v8_dtor_d5d87(this as *mut WithIsolateMixin_TestWithPlatform);
    }

    #[inline]
    pub unsafe fn v8_ctor_2cb12(this: *mut Self) {
        WithIsolateMixin_TestWithPlatform::v8_ctor_cdf14(this as *mut WithIsolateMixin_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const v8_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
    }

    #[inline]
    pub unsafe fn MakeName_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        str_: *const i8,
        suffix: i32,
    ) -> DirectHandle<String_> {
        rt::local!(buffer, __Cr_array_b7f31<i8, 128>);
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(buffer),
            c"%s%d".as_ptr(),
            rt::va!(str_, suffix),
        );
        DirectHandle::<String_>::internal_new_T_674_f08ef(Self::MakeString_Isolate_ptr(
            isolate,
            __Cr_array_b7f31::<i8, 128>::data(buffer),
        ))
    }

    #[inline]
    pub unsafe fn MakeName(this: *mut Self, str_: *const i8, suffix: i32) -> DirectHandle<String_> {
        Self::MakeName_Isolate_ptr(Self::i_isolate(this), str_, suffix)
    }

    #[inline]
    pub unsafe fn MakeString_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        str_: *const i8,
    ) -> Handle<String_> {
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        Factory::InternalizeUtf8String(factory, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(str_))
    }

    #[inline]
    pub unsafe fn MakeString(this: *mut Self, str_: *const i8) -> Handle<String_> {
        Self::MakeString_Isolate_ptr(Self::i_isolate(this), str_)
    }

    #[inline]
    pub unsafe fn GetGlobal_JSFunction_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        name: *const i8,
    ) -> DirectHandle<JSFunction> {
        let str_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            crate::src::execution::isolate::Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
        ));
        let value = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(
                    crate::src::execution::isolate::Isolate::global_object(isolate),
                ),
                DirectHandle::<Name>::new_T_669::<String_>(str_name),
            )
            .ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, JSFunction>(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetGlobal_JSFunction(this: *mut Self, name: *const i8) -> DirectHandle<JSFunction> {
        Self::GetGlobal_JSFunction_Isolate_ptr(Self::i_isolate(this), name)
    }

    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr_Local_Context_i8_ptr(
        isolate: *mut Isolate,
        context: Local<Context>,
        source: *const i8,
    ) -> MaybeLocal<Value> {
        Self::TryRunJS_Local_Context(
            context,
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(isolate, source, new_string_type::kNormal, -1),
            ),
        )
    }

    #[inline]
    pub unsafe fn RunJS_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> Local<Value> {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewExternalOneByte(
                    WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                    source,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn CompileWithOrigin(
        this: *mut Self,
        source: Local<crate::include::v8_primitive::String_>,
        origin_url: Local<crate::include::v8_primitive::String_>,
        is_shared_cross_origin: bool,
    ) -> Local<Script> {
        let isolate = Isolate::GetCurrent();
        rt::local!(origin, ScriptOrigin);
        ScriptOrigin::ctor(
            origin,
            Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(origin_url),
            0,
            0,
            is_shared_cross_origin,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        MaybeLocal::<Script>::ToLocalChecked(&mut ScriptCompiler::Compile(
            Isolate::GetCurrentContext(isolate),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ))
    }

    #[inline]
    pub unsafe fn NewNumber(this: *mut Self, value: f64) -> Local<Number> {
        Number::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            value,
        )
    }

    #[inline]
    pub unsafe fn ExpectString(this: *mut Self, code: *const i8, expected: *const i8) {
        let result = Self::RunJS(this, code);
        rt::check!(Value::IsString(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        rt::local!(utf8, String__Utf8Value);
        String__Utf8Value::ctor(utf8, Isolate::GetCurrent(), result);
        let _utf8 = rt::guard(utf8);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, strcmp(expected, String__Utf8Value::op_deref(utf8)));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected, *utf8)");
    }
}

pub static WithIsolateScopeMixin_b68d_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_8a43>>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_8a43> {
            destroy: WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_dtor_9334d,
            delete: |p0| unsafe {
                WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_dtor_9334d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_dtor_9334d(
                    (p0 as *mut u8).sub(16) as *mut WithIsolateScopeMixin<WithIsolateMixin_8a43>
                )
            },
            delete: |p0| unsafe {
                WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_dtor_9334d(
                    (p0 as *mut u8).sub(16) as *mut WithIsolateScopeMixin<WithIsolateMixin_8a43>
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithIsolateScopeMixin<WithIsolateMixin_8a43> {
    #[inline]
    pub unsafe fn v8_dtor_9334d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_b68d_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateScopeMixin_b68d_VTABLE.0.1.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_8a43::v8_dtor_61f34(this as *mut WithIsolateMixin_8a43);
    }

    #[inline]
    pub unsafe fn v8_ctor_0d5b7(this: *mut Self) {
        WithIsolateMixin_8a43::v8_ctor_88304(this as *mut WithIsolateMixin_8a43);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_b68d_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateScopeMixin_b68d_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43));
    }
}

pub static WithIsolateScopeMixin_7a61_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_34c0>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_34c0> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_34c0>::v8_dtor_7f76a,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_34c0>::v8_dtor_7f76a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_34c0> {
    #[inline]
    pub unsafe fn v8_dtor_7f76a(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7a61_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_34c0::v8_dtor_6cb1d(this as *mut WithIsolateMixin_34c0);
    }

    #[inline]
    pub unsafe fn v8_ctor_2b48c(this: *mut Self) {
        WithIsolateMixin_34c0::v8_ctor_c7ceb(this as *mut WithIsolateMixin_34c0);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7a61_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0));
    }
}

pub static WithIsolateScopeMixin_d3d0_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_TestJSSharedMemoryWithPlatform> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_dtor_283b2,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_dtor_283b2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform> {
    #[inline]
    pub unsafe fn v8_dtor_283b2(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_d3d0_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_dtor_32c27(
            this as *mut WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_c660e(this: *mut Self) {
        WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_ctor_1cffb(
            this as *mut WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_d3d0_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        ));
    }
}

pub static WithIsolateScopeMixin_fde5_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_dc3d>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_dc3d> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::v8_dtor_c19f7,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::v8_dtor_c19f7(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_dc3d> {
    #[inline]
    pub unsafe fn v8_dtor_c19f7(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fde5_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_dc3d::v8_dtor_5d5ac(this as *mut WithIsolateMixin_dc3d);
    }

    #[inline]
    pub unsafe fn v8_ctor_a556f(this: *mut Self) {
        WithIsolateMixin_dc3d::v8_ctor_0418d(this as *mut WithIsolateMixin_dc3d);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fde5_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d));
    }
}

pub static WithIsolateScopeMixin_3d84_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_SharedHeapEmptyTestPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_SharedHeapEmptyTestPlatform> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::v8_dtor_8c347,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::v8_dtor_8c347(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform> {
    #[inline]
    pub unsafe fn v8_dtor_8c347(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_3d84_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_dtor_2598b(
            this as *mut WithIsolateMixin_SharedHeapEmptyTestPlatform,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_c3eb0(this: *mut Self) {
        WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_ctor_1563b(
            this as *mut WithIsolateMixin_SharedHeapEmptyTestPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_3d84_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixin_SharedHeapEmptyTestPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixin_SharedHeapEmptyTestPlatform,
        ));
    }
}

pub type WithIsolateScopeMixin_af6f =
    WithIsolateScopeMixin<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>>;

pub type WithIsolateScopeMixin_af6f_vtable =
    WithIsolateScopeMixin_vtable<WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>>;

pub static WithIsolateScopeMixin_af6f_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_af6f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_af6f_vtable {
            destroy: WithIsolateScopeMixin_af6f::v8_dtor_1ab9e,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_af6f::v8_dtor_1ab9e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn v8_dtor_1ab9e(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_af6f_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_dtor_568ce(
            this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_970e1(this: *mut Self) {
        WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_ctor_25dad(
            this as *mut WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_af6f_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>,
            ));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin::<WithSingleThreadedDefaultPlatformMixin_Test, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithSingleThreadedDefaultPlatformMixin_Test, 0>,
            ));
    }
}

pub type WithIsolateScopeMixin_fc78 =
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>>;

pub type WithIsolateScopeMixin_fc78_vtable =
    WithIsolateScopeMixin_vtable<WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>>;

pub static WithIsolateScopeMixin_fc78_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_fc78_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_fc78_vtable {
            destroy: WithIsolateScopeMixin_fc78::v8_dtor_1dd11,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_fc78::v8_dtor_1dd11(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_fc78 {
    #[inline]
    pub unsafe fn v8_dtor_1dd11(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fc78_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_addfe(
            this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_85cb9(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_ctor_d0d42(
            this as *mut WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fc78_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
            ));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
            ));
    }
}

pub type WithIsolateScopeMixin_daf8 =
    WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>>;

pub type WithIsolateScopeMixin_daf8_vtable =
    WithIsolateScopeMixin_vtable<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>>;

pub static WithIsolateScopeMixin_daf8_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_daf8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_daf8_vtable {
            destroy: WithIsolateScopeMixin_daf8::v8_dtor_918f5,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_daf8::v8_dtor_918f5(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_daf8 {
    #[inline]
    pub unsafe fn v8_dtor_918f5(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_daf8_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_dtor_af590(
            this as *mut WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_61267(this: *mut Self) {
        WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_ctor_72f9d(
            this as *mut WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_daf8_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>,
            ));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin::<WithMockPlatformMixin_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform, 0>,
            ));
    }
}

pub static WithIsolateScopeMixin_0583_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_WithCppHeap_TestWithPlatform> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::v8_dtor_04bf8,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::v8_dtor_04bf8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform> {
    #[inline]
    pub unsafe fn v8_dtor_04bf8(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_0583_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_dtor_c29bf(
            this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_d4bee(this: *mut Self) {
        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_ctor_964b7(
            this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_0583_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
    }
}

pub static WithIsolateScopeMixin_e382_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_42f9>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_42f9> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_42f9>::v8_dtor_ddd48,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_42f9>::v8_dtor_ddd48(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_42f9> {
    #[inline]
    pub unsafe fn v8_dtor_ddd48(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_e382_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_42f9::v8_dtor_0e318(this as *mut WithIsolateMixin_42f9);
    }

    #[inline]
    pub unsafe fn v8_ctor_815ef(this: *mut Self) {
        WithIsolateMixin_42f9::v8_ctor_e3d02(this as *mut WithIsolateMixin_42f9);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_e382_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_42f9::v8_isolate(this as *const WithIsolateMixin_42f9));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_42f9::v8_isolate(this as *const WithIsolateMixin_42f9));
    }
}

pub static WithIsolateScopeMixin_f9b2_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_d51d>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_d51d> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_d51d>::v8_dtor_01e18,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_d51d>::v8_dtor_01e18(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_d51d> {
    #[inline]
    pub unsafe fn v8_dtor_01e18(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_f9b2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_d51d::v8_dtor_c44b2(this as *mut WithIsolateMixin_d51d);
    }

    #[inline]
    pub unsafe fn v8_ctor_ab396(this: *mut Self) {
        WithIsolateMixin_d51d::v8_ctor_a1bfe(this as *mut WithIsolateMixin_d51d);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_f9b2_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d));
    }
}

pub static WithIsolateScopeMixin_7b75_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_9c72>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_9c72> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_9c72>::v8_dtor_aa248,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_9c72>::v8_dtor_aa248(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_9c72> {
    #[inline]
    pub unsafe fn v8_dtor_aa248(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7b75_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_9c72::v8_dtor_c4141(this as *mut WithIsolateMixin_9c72);
    }

    #[inline]
    pub unsafe fn v8_ctor_55519(this: *mut Self) {
        WithIsolateMixin_9c72::v8_ctor_912db(this as *mut WithIsolateMixin_9c72);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7b75_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72));
    }
}

pub type WithIsolateScopeMixin_2fbc =
    WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>>;

pub type WithIsolateScopeMixin_2fbc_vtable =
    WithIsolateScopeMixin_vtable<WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>>;

pub static WithIsolateScopeMixin_2fbc_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2fbc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2fbc_vtable {
            destroy: WithIsolateScopeMixin_2fbc::v8_dtor_ef10f,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2fbc::v8_dtor_ef10f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_2fbc {
    #[inline]
    pub unsafe fn v8_dtor_ef10f(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2fbc_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_dtor_7f319(
            this as *mut WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_9327e(this: *mut Self) {
        WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_ctor_546dc(
            this as *mut WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2fbc_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin::<
            WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
            0,
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin::<
            WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
            0,
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
        ));
    }
}

pub type WithIsolateScopeMixin_2df2 = WithIsolateScopeMixin<WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>>;

pub type WithIsolateScopeMixin_2df2_vtable = WithIsolateScopeMixin_vtable<WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>>;

pub static WithIsolateScopeMixin_2df2_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2df2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2df2_vtable {
            destroy: WithIsolateScopeMixin_2df2::v8_dtor_26bb9,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2df2::v8_dtor_26bb9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_2df2 {
    #[inline]
    pub unsafe fn v8_dtor_26bb9(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2df2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_dtor_ff573(this as *mut WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>);
    }

    #[inline]
    pub unsafe fn v8_ctor_602fa(this: *mut Self) {
        WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_ctor_2bd1d(this as *mut WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2df2_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(this as *const WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(this as *const WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>));
    }
}

pub type WithIsolateScopeMixin_1900 = WithIsolateScopeMixin<
    WithIsolateMixin<
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
        0,
    >,
>;

pub type WithIsolateScopeMixin_2776 =
    WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>>;

pub type WithIsolateScopeMixin_2776_vtable =
    WithIsolateScopeMixin_vtable<WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>>;

pub type WithIsolateScopeMixin_1900_vtable = WithIsolateScopeMixin_vtable<
    WithIsolateMixin<
        crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
        0,
    >,
>;

pub static WithIsolateScopeMixin_1900_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_1900_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_1900_vtable {
            destroy: WithIsolateScopeMixin_1900::v8_dtor_5165d,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_1900::v8_dtor_5165d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe {
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(p0 as *mut crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static WithIsolateScopeMixin_2776_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2776_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2776_vtable {
            destroy: WithIsolateScopeMixin_2776::v8_dtor_1079a,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2776::v8_dtor_1079a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe {
                WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(
                    p0 as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
                )
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_2776 {
    #[inline]
    pub unsafe fn v8_dtor_1079a(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2776_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_dtor_6270c(
            this as *mut WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_b4956(this: *mut Self) {
        WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_ctor_5204f(
            this as *mut WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2776_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>,
            ));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin::<WithMockPlatformMixin_WasmUninitializedTestBase, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin_WasmUninitializedTestBase, 0>,
            ));
    }
}

impl WithIsolateScopeMixin_1900 {
    #[inline]
    pub unsafe fn v8_dtor_5165d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_1900_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin::<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >::v8_dtor_050cb(
            this as *mut WithIsolateMixin<
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
                0,
            >,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_003ee(this: *mut Self) {
        WithIsolateMixin::<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >::v8_ctor_a2ff1(
            this as *mut WithIsolateMixin<
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
                0,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_1900_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin::<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >::v8_isolate(
            this as *const WithIsolateMixin<
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
                0,
            >,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin::<
            crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
            0,
        >::v8_isolate(
            this as *const WithIsolateMixin<
                crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
                0,
            >,
        ));
    }
}

pub static WithIsolateScopeMixin_4a4c_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_vtable<WithIsolateMixin_WasmUninitializedTestBase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateScopeMixin_vtable::<WithIsolateMixin_WasmUninitializedTestBase> {
        destroy: WithIsolateScopeMixin::<WithIsolateMixin_WasmUninitializedTestBase>::v8_dtor_24e6c,
        delete: |p0| unsafe {
            WithIsolateScopeMixin::<WithIsolateMixin_WasmUninitializedTestBase>::v8_dtor_24e6c(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithIsolateScopeMixin<WithIsolateMixin_WasmUninitializedTestBase> {
    #[inline]
    pub unsafe fn v8_dtor_24e6c(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_4a4c_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_WasmUninitializedTestBase::v8_dtor_b69ef(
            this as *mut WithIsolateMixin_WasmUninitializedTestBase,
        );
    }

    #[inline]
    pub unsafe fn v8_ctor_1bbac(this: *mut Self) {
        WithIsolateMixin_WasmUninitializedTestBase::v8_ctor_b1d79(
            this as *mut WithIsolateMixin_WasmUninitializedTestBase,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_4a4c_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        ));
    }
}

impl<T: Copy> WithIsolateScopeMixin<WithIsolateMixin<T, 0>> {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>)
    }

    #[inline]
    pub unsafe fn RunJS_Local_Context_i8_ptr(
        this: *mut Self,
        context: Local<Context>,
        source: *const i8,
    ) -> Local<Value> {
        Self::RunJS_Local_Context_Local_String_(
            this,
            context,
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>),
                    source,
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: *const i8) -> MaybeLocal<Value> {
        Self::TryRunJS_Local_String_(
            this,
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>),
                    source,
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            NEW_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }

    #[inline]
    pub unsafe fn NewString(this: *mut Self, string: *const i8) -> Local<crate::include::v8_primitive::String_> {
        MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
            &mut crate::include::v8_primitive::String_::NewFromUtf8(
                WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>),
                string,
                new_string_type::kNormal,
                -1,
            ),
        )
    }

    #[inline]
    pub unsafe fn EmptyMessageQueues(this: *mut Self) {
        while PumpMessageLoop(
            V8::GetCurrentPlatform(),
            WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>),
            message_loop_behavior::kDoNotWait,
        ) {}
    }

    #[inline]
    pub unsafe fn RunJS_Local_Context_Local_String_(
        this: *mut Self,
        context: Local<Context>,
        source: Local<crate::include::v8_primitive::String_>,
    ) -> Local<Value> {
        MaybeLocal::<Value>::ToLocalChecked(&mut Self::TryRunJS_Local_Context(context, source))
    }
}

impl<T: Copy, const N: u32> WithIsolateScopeMixin<WithIsolateMixin<T, N>> {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>)
            as *mut crate::src::execution::isolate::Isolate
    }

    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local<Value> {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal::<crate::include::v8_primitive::String_>::ToLocalChecked(
                &mut crate::include::v8_primitive::String_::NewFromUtf8(
                    WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>),
                    source,
                    new_string_type::kNormal,
                    -1,
                ),
            ),
        )
    }

    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr_Local_String_(
        isolate: *mut Isolate,
        source: Local<crate::include::v8_primitive::String_>,
    ) -> MaybeLocal<Value> {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }

    #[inline]
    pub unsafe fn TryRunJS_Local_Context(
        context: Local<Context>,
        source: Local<crate::include::v8_primitive::String_>,
    ) -> MaybeLocal<Value> {
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(Local::<Script>::op_arrow(&raw const script), context)
    }

    #[inline]
    pub unsafe fn RunJS_Local_String_(
        this: *mut Self,
        source: Local<crate::include::v8_primitive::String_>,
    ) -> Local<Value> {
        MaybeLocal::<Value>::ToLocalChecked(&mut Self::TryRunJS_Local_String_(this, source))
    }

    #[inline]
    pub unsafe fn TryRunJS_Local_String_(
        this: *mut Self,
        source: Local<crate::include::v8_primitive::String_>,
    ) -> MaybeLocal<Value> {
        Self::TryRunJS_Isolate_ptr_Local_String_(
            WithIsolateMixin::<T, N>::v8_isolate(this as *const WithIsolateMixin<T, N>),
            source,
        )
    }
}

impl<T: Copy> WithIsolateScopeMixin<WithIsolateMixin<WithDefaultPlatformMixin<T>, 0>> {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin<TMixin> {
    pub base: TMixin,
    pub context_: Global<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithContextMixin<TMixin>),
    pub delete: unsafe fn(*mut WithContextMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithContextMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithContextMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithContextMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithContextMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_5d46_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>> {
        destroy: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>::v8_dtor_798e4,
        delete: |p0| unsafe {
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>::v8_dtor_798e4(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static TestWithContext_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>> {
        destroy: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f,
        delete: |p0| unsafe {
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithContextMixin_0b43_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_8a43>>>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_8a43>> {
            destroy: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_dtor_15380,
            delete: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_dtor_15380(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_dtor_15380(
                    (p0 as *mut u8).sub(16) as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>
                )
            },
            delete: |p0| unsafe {
                WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_dtor_15380(
                    (p0 as *mut u8).sub(16) as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub static TestJSSharedMemoryWithContext_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>> {
        destroy:
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::v8_dtor_df7dc,
        delete: |p0| unsafe {
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::v8_dtor_df7dc(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static TestShadowRealmWithContext_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>> {
        destroy: WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>::v8_dtor_edfee,
        delete: |p0| unsafe {
            WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_dc3d>>::v8_dtor_edfee(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithContextMixin_45ed_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<WithFinalizationRegistryMixin_TestWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<WithFinalizationRegistryMixin_TestWithIsolate> {
        destroy: WithContextMixin::<WithFinalizationRegistryMixin_TestWithIsolate>::v8_dtor_27772,
        delete: |p0| unsafe {
            WithContextMixin::<WithFinalizationRegistryMixin_TestWithIsolate>::v8_dtor_27772(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub type WithContextMixin_1866 =
    WithContextMixin<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>>;

pub type WithContextMixin_1866_vtable =
    WithContextMixin_vtable<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>>;

pub static WithContextMixin_1866_VTABLE: rt::Const<(rt::VTable<WithContextMixin_1866_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_1866_vtable {
            destroy: WithContextMixin_1866::v8_dtor_45ab2,
            delete: |p0| unsafe {
                WithContextMixin_1866::v8_dtor_45ab2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static TestWithHeapInternalsAndContext_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<TestWithHeapInternals>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<TestWithHeapInternals> {
        destroy: WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950,
        delete: |p0| unsafe {
            WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

pub static WithContextMixin_785a_VTABLE: rt::Const<(rt::VTable<WithContextMixin_vtable<WithHeapInternals_c6dd>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_vtable::<WithHeapInternals_c6dd> {
            destroy: WithContextMixin::<WithHeapInternals_c6dd>::v8_dtor_da90b,
            delete: |p0| unsafe {
                WithContextMixin::<WithHeapInternals_c6dd>::v8_dtor_da90b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static WithContextMixin_bafd_VTABLE: rt::Const<(rt::VTable<WithContextMixin_vtable<WithHeapInternals_f0e5>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_vtable::<WithHeapInternals_f0e5> {
            destroy: WithContextMixin::<WithHeapInternals_f0e5>::v8_dtor_e6cd2,
            delete: |p0| unsafe {
                WithContextMixin::<WithHeapInternals_f0e5>::v8_dtor_e6cd2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub type WithContextMixin_5831 =
    WithContextMixin<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>>;

pub type WithContextMixin_5831_vtable =
    WithContextMixin_vtable<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>>;

pub static WithContextMixin_5831_VTABLE: rt::Const<(rt::VTable<WithContextMixin_5831_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_5831_vtable {
            destroy: WithContextMixin_5831::v8_dtor_5e00b,
            delete: |p0| unsafe {
                WithContextMixin_5831::v8_dtor_5e00b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub type WithContextMixin_0480 =
    WithContextMixin<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>>;

pub type WithContextMixin_0480_vtable =
    WithContextMixin_vtable<WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>>;

pub static WithContextMixin_0480_VTABLE: rt::Const<(rt::VTable<WithContextMixin_0480_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_0480_vtable {
            destroy: WithContextMixin_0480::v8_dtor_61b0f,
            delete: |p0| unsafe {
                WithContextMixin_0480::v8_dtor_61b0f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

pub static WithContextMixin_TestWithIsolateAndZone_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_vtable<TestWithIsolateAndZone>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_vtable::<TestWithIsolateAndZone> {
        destroy: WithContextMixin::<TestWithIsolateAndZone>::v8_dtor_2c367,
        delete: |p0| unsafe {
            WithContextMixin::<TestWithIsolateAndZone>::v8_dtor_2c367(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>> {
    #[inline]
    pub unsafe fn v8_ctor_4e4ff(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform_1>::v8_ctor_0b60a(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>,
        );
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5d46_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_798e4(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5d46_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform_1>::v8_dtor_75b35(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>,
        );
    }
}

impl WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>> {
    #[inline]
    pub unsafe fn v8_ctor_6507f(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const TestWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_59c8f(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }
}

impl WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>> {
    #[inline]
    pub unsafe fn v8_ctor_c4252(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_ctor_0d5b7(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_8a43>,
        );
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0b43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithContextMixin_0b43_VTABLE.0.1.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_15380(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0b43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithContextMixin_0b43_VTABLE.0.1.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin::<WithIsolateMixin_8a43>::v8_dtor_9334d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_8a43>,
        );
    }
}

impl WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>> {
    #[inline]
    pub unsafe fn v8_ctor_e2171(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_ctor_c660e(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_df7dc(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_dtor_283b2(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
    }
}

impl WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_dc3d>> {
    #[inline]
    pub unsafe fn v8_ctor_4fd15(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::v8_ctor_a556f(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_dc3d>,
        );
        *(this as *mut *const rt::Table) = &raw const TestShadowRealmWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_edfee(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestShadowRealmWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin::<WithIsolateMixin_dc3d>::v8_dtor_c19f7(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_dc3d>,
        );
    }
}

impl WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate> {
    #[inline]
    pub unsafe fn v8_ctor_fdb26(this: *mut Self) {
        WithFinalizationRegistryMixin_TestWithIsolate::ctor(this as *mut WithFinalizationRegistryMixin_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_45ed_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_27772(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_45ed_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithFinalizationRegistryMixin_TestWithIsolate::dtor(this as *mut WithFinalizationRegistryMixin_TestWithIsolate);
    }
}

impl WithContextMixin_1866 {
    #[inline]
    pub unsafe fn v8_ctor_33ae9(this: *mut Self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>::internal_ctor_7895f(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_1866_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_45ab2(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_1866_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin::<WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithCustomSpace_TestWithPlatform, 0>,
            ),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>::internal_dtor_5a7c3(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>,
        );
    }
}

impl WithContextMixin<TestWithHeapInternals> {
    #[inline]
    pub unsafe fn v8_ctor_33983(this: *mut Self) {
        TestWithHeapInternals::internal_ctor_86710(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_0d950(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        TestWithHeapInternals::internal_dtor_21f86(this as *mut TestWithHeapInternals);
    }
}

impl WithContextMixin<WithHeapInternals_c6dd> {
    #[inline]
    pub unsafe fn v8_ctor_c4d7e(this: *mut Self) {
        WithHeapInternals_c6dd::internal_ctor_90930(this as *mut WithHeapInternals_c6dd);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_785a_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_da90b(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_785a_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithHeapInternals_c6dd::internal_dtor_bdd07(this as *mut WithHeapInternals_c6dd);
    }
}

impl WithContextMixin<WithHeapInternals_f0e5> {
    #[inline]
    pub unsafe fn v8_ctor_23f5d(this: *mut Self) {
        WithHeapInternals_f0e5::internal_ctor_f8174(this as *mut WithHeapInternals_f0e5);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_bafd_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_e6cd2(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_bafd_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithHeapInternals_f0e5::internal_dtor_0ad82(this as *mut WithHeapInternals_f0e5);
    }
}

impl WithContextMixin_5831 {
    #[inline]
    pub unsafe fn v8_ctor_4c953(this: *mut Self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>::internal_ctor_4644a(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5831_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
            ),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_5e00b(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5831_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin::<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, 0>,
            ),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>::internal_dtor_a1d9e(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>,
        );
    }
}

impl WithContextMixin_0480 {
    #[inline]
    pub unsafe fn v8_ctor_78271(this: *mut Self) {
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>::internal_ctor_72107(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0480_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(this as *const WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::new(), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(&raw mut (*this).context_.base, WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(this as *const WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>), &raw const context);
    }

    #[inline]
    pub unsafe fn v8_dtor_61b0f(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0480_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(&raw const (*this).context_.base, WithIsolateMixin::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>::v8_isolate(this as *const WithIsolateMixin<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform, 0>))));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>::internal_dtor_d6668(
            this as *mut WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>,
        );
    }
}

impl WithContextMixin<TestWithIsolateAndZone> {
    #[inline]
    pub unsafe fn v8_ctor_20f5d(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const WithContextMixin_TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }

    #[inline]
    pub unsafe fn v8_dtor_2c367(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithContextMixin_TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local::<Context>::op_arrow(&PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
        Global::<Context>::dtor(&raw mut (*this).context_);
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }
}

impl<TMixin: Copy> WithContextMixin<TMixin> {
    #[inline]
    pub unsafe fn context<T: Copy>(this: *const Self) -> Local<Context> { Self::v8_context::<T>(this) }

    #[inline]
    pub unsafe fn v8_context<T: Copy>(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin::<T, 0>::v8_isolate(this as *const WithIsolateMixin<T, 0>),
        )
    }

    #[inline]
    pub unsafe fn SetGlobalProperty<T: Copy>(this: *mut Self, name: *const i8, value: Local<Value>) {
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(
                &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                    Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                        &Self::v8_context::<T>(this)
                    ))),
                    Self::v8_context::<T>(this),
                    Local::<Value>::new_T_373::<crate::include::v8_primitive::String_>(WithIsolateScopeMixin::<
                        WithIsolateMixin<T, 0>,
                    >::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin<T, 0>>,
                        name
                    )),
                    value
                )
            ),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExtension_vtable {
    pub destroy: unsafe fn(*mut PrintExtension),
    pub delete: unsafe fn(*mut PrintExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut PrintExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static PrintExtension_VTABLE: rt::Const<(rt::VTable<PrintExtension_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PrintExtension_vtable {
        destroy: PrintExtension::dtor,
        delete: |p0| unsafe {
            PrintExtension::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
            PrintExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
        },
    },
},));

impl PrintExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }
}

pub static PrintExtension_kName: rt::Const<*const i8> = rt::Const::new(c"v8/print".as_ptr());

impl PrintExtension {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            *PrintExtension_kName.p(),
            c"native function print();".as_ptr(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const PrintExtension_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Local<crate::include::v8_primitive::String_>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::New(
            isolate,
            Some(Self::Print),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }

    #[inline]
    pub unsafe fn Print(info: *const FunctionCallbackInfo<Value>) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo::<Value>::Length(info) {
            {
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)));
                rt::local!(str_, String__Utf8Value);
                String__Utf8Value::ctor(
                    str_,
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                    FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, i),
                );
                let _str = rt::guard(str_);
                if String__Utf8Value::op_deref(str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(String__Utf8Value::op_deref(str_)));
            }
            i = i.wrapping_add(1);
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

/// Run a ScriptStreamingTask in a separate thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread {
    pub base: Thread,
    pub task_: *mut ScriptCompiler_ScriptStreamingTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamerThread_vtable {
    pub destroy: unsafe fn(*mut StreamerThread),
    pub delete: unsafe fn(*mut StreamerThread),
    pub Run: unsafe fn(*mut StreamerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut StreamerThread),
    pub Dispatch: unsafe fn(*mut StreamerThread),
}

impl rt::Destroy for StreamerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StreamerThread) { StreamerThread::dtor(this) }
}

pub static StreamerThread_VTABLE: rt::Const<(rt::VTable<StreamerThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamerThread_vtable {
        destroy: StreamerThread::dtor,
        delete: |p0| unsafe {
            StreamerThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: StreamerThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl StreamerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn StartThreadForTaskAndJoin(task: *mut ScriptCompiler_ScriptStreamingTask) {
        rt::local!(thread, Self);
        Self::ctor(thread, task);
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        Thread::Join(thread as *mut Thread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, task: *mut ScriptCompiler_ScriptStreamingTask) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new());
        (*this).base.vptr = &raw const StreamerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).task_ = task;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { ScriptCompiler_ScriptStreamingTask::Run((*this).task_); }
}

#[inline]
pub unsafe fn TryRunJS(isolate: *mut Isolate, context: Local<Context>, source: *const i8) -> MaybeLocal<Value> {
    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS_Isolate_ptr_Local_Context_i8_ptr(
        isolate, context, source,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOneByteResource {
    pub base: String__ExternalOneByteStringResource,
    pub data_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticOneByteResource_vtable {
    pub destroy: unsafe fn(*mut StaticOneByteResource),
    pub delete: unsafe fn(*mut StaticOneByteResource),
    pub IsCacheable: unsafe fn(*const StaticOneByteResource) -> bool,
    pub Unaccount: unsafe fn(*mut StaticOneByteResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const StaticOneByteResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const StaticOneByteResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut StaticOneByteResource),
    pub Lock: unsafe fn(*const StaticOneByteResource),
    pub Unlock: unsafe fn(*const StaticOneByteResource),
    pub data: unsafe fn(*const StaticOneByteResource) -> *const i8,
    pub length: unsafe fn(*const StaticOneByteResource) -> usize,
}

pub static StaticOneByteResource_VTABLE: rt::Const<(rt::VTable<StaticOneByteResource_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StaticOneByteResource_vtable {
            destroy: StaticOneByteResource::dtor,
            delete: |p0| unsafe {
                StaticOneByteResource::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IsCacheable: |p0| unsafe {
                String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
            },
            Unaccount: |p0, p1| unsafe {
                String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
            },
            EstimateMemoryUsage: |p0| unsafe {
                String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
            },
            EstimateSharedMemoryUsage: |p0, p1| unsafe {
                String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                    p0 as *const String__ExternalStringResourceBase,
                    p1,
                )
            },
            Dispose: |p0| unsafe {
                String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
            },
            Lock: |p0| unsafe {
                String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase)
            },
            Unlock: |p0| unsafe {
                String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
            },
            data: StaticOneByteResource::data,
            length: StaticOneByteResource::length,
        },
    },));

impl StaticOneByteResource {
    #[inline]
    pub unsafe fn new(data: *const i8) -> Self {
        let mut this = Self { base: String__ExternalOneByteStringResource::new(), data_: data };
        this.base.base.vptr = &raw const StaticOneByteResource_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        String__ExternalOneByteStringResource::dtor(this as *mut String__ExternalOneByteStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const i8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { rt::strlen((*this).data_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin<TMixin> {
    pub base: TMixin,
}

pub type TestWithNativeContextAndCounters =
    WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub type TestWithNativeContextAndCounters_vtable =
    WithInternalIsolateMixin_vtable<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>>;

pub static TestWithNativeContextAndCounters_VTABLE: rt::Const<(rt::VTable<TestWithNativeContextAndCounters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContextAndCounters_vtable {
            destroy: TestWithNativeContextAndCounters::internal_dtor_a8d2b,
            delete: |p0| unsafe {
                TestWithNativeContextAndCounters::internal_dtor_a8d2b(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn internal_dtor_a8d2b(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>::v8_dtor_798e4(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_aba1b(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>::v8_ctor_4e4ff(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform_1>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContextAndCounters_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type TestWithNativeContext =
    WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub type TestWithNativeContext_vtable =
    WithInternalIsolateMixin_vtable<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub static TestWithNativeContext_VTABLE: rt::Const<(rt::VTable<TestWithNativeContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContext_vtable {
            destroy: TestWithNativeContext::internal_dtor_fe459,
            delete: |p0| unsafe {
                TestWithNativeContext::internal_dtor_fe459(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn internal_dtor_fe459(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_9bc85(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContext_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn RunJS_JSFunction(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            Object,
            JSFunction,
        >(
            Self::RunJSInternal_ExternalOneByteStringResource_ptr(this, source),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn RunJSInternal_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> Handle<Object> {
        Utils::OpenHandle_Data_ptr(
            Local::<Value>::op_deref(
                &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS_ExternalOneByteStringResource_ptr(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    source,
                ),
            ) as *const Data,
            false,
        )
    }
}

pub type WithInternalIsolateMixin_3017 =
    WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>>;

pub type WithInternalIsolateMixin_3017_vtable =
    WithInternalIsolateMixin_vtable<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>>;

pub static WithInternalIsolateMixin_3017_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_3017_vtable>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_3017_vtable {
            destroy: WithInternalIsolateMixin_3017::internal_dtor_9d43a,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_3017::internal_dtor_9d43a(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithInternalIsolateMixin_3017::internal_dtor_9d43a(
                    (p0 as *mut u8).sub(16) as *mut WithInternalIsolateMixin_3017
                )
            },
            delete: |p0| unsafe {
                WithInternalIsolateMixin_3017::internal_dtor_9d43a(
                    (p0 as *mut u8).sub(16) as *mut WithInternalIsolateMixin_3017
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithInternalIsolateMixin_3017 {
    #[inline]
    pub unsafe fn internal_dtor_9d43a(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_dtor_15380(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_63d76(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_8a43>>::v8_ctor_c4252(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_8a43>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_3017_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithInternalIsolateMixin_3017_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub type TestJSSharedMemoryWithNativeContext =
    WithInternalIsolateMixin<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>>;

pub type TestJSSharedMemoryWithNativeContext_vtable = WithInternalIsolateMixin_vtable<
    WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
>;

pub static TestJSSharedMemoryWithNativeContext_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithNativeContext_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithNativeContext_vtable {
        destroy: TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithNativeContext::internal_dtor_4ca7a(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestJSSharedMemoryWithNativeContext {
    #[inline]
    pub unsafe fn internal_dtor_4ca7a(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::v8_dtor_df7dc(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_0fb5c(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::v8_ctor_e2171(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithNativeContext_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_1626_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    WithInternalIsolateMixin_vtable::<WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>> {
                        destroy: WithInternalIsolateMixin::<
                            WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>,
                        >::internal_dtor_ad5a1,
                        delete: |p0| unsafe {
                            WithInternalIsolateMixin::<WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>>::internal_dtor_ad5a1(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                        TestBody: |p0| rt::pure_virtual(),
                        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                    },
            },
        ),
    );

impl WithInternalIsolateMixin<WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>> {
    #[inline]
    pub unsafe fn internal_dtor_ad5a1(this: *mut Self) {
        WithContextMixin::<WithFinalizationRegistryMixin_TestWithIsolate>::v8_dtor_27772(
            this as *mut WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_c9887(this: *mut Self) {
        WithContextMixin::<WithFinalizationRegistryMixin_TestWithIsolate>::v8_ctor_fdb26(
            this as *mut WithContextMixin<WithFinalizationRegistryMixin_TestWithIsolate>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_1626_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static internal_TestWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>> {
        destroy:
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>> {
    #[inline]
    pub unsafe fn internal_dtor_c5dbb(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_2ab5f(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const internal_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestJSSharedMemoryWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>> {
                destroy: WithInternalIsolateMixin::<
                    WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
                >::internal_dtor_526f5,
                delete: |p0| unsafe {
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                TestBody: |p0| rt::pure_virtual(),
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            },
    },
));

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>> {
    #[inline]
    pub unsafe fn internal_dtor_526f5(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_dtor_283b2(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_10ddf(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestJSSharedMemoryWithPlatform>::v8_ctor_c660e(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_38e2_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>> {
                    destroy: WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
                    >::internal_dtor_57407,
                    delete: |p0| unsafe {
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>>::internal_dtor_57407(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                    TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                    TestBody: |p0| rt::pure_virtual(),
                    Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                },
        },
    ),
);

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>> {
    #[inline]
    pub unsafe fn internal_dtor_57407(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::v8_dtor_8c347(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_b6621(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_SharedHeapEmptyTestPlatform>::v8_ctor_c3eb0(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_SharedHeapEmptyTestPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_38e2_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_9c7e_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin_fc78>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin_fc78> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin_fc78>::internal_dtor_89a99,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin_fc78>::internal_dtor_89a99(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin_fc78> {
    #[inline]
    pub unsafe fn internal_dtor_89a99(this: *mut Self) {
        WithIsolateScopeMixin_fc78::v8_dtor_1dd11(this as *mut WithIsolateScopeMixin_fc78);
    }

    #[inline]
    pub unsafe fn internal_ctor_c66c3(this: *mut Self) {
        WithIsolateScopeMixin_fc78::v8_ctor_85cb9(this as *mut WithIsolateScopeMixin_fc78);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_9c7e_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_091f_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>>,
)> = rt::Const::new(
    (
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots:
                WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>> {
                    destroy: WithInternalIsolateMixin::<
                        WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    >::internal_dtor_e3049,
                    delete: |p0| unsafe {
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::internal_dtor_e3049(p0);
                        rt::operator_delete(p0 as *mut rt::c_void);
                    },
                    SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
                    TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
                    TestBody: |p0| rt::pure_virtual(),
                    Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                },
        },
    ),
);

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>> {
    #[inline]
    pub unsafe fn internal_dtor_e3049(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::v8_dtor_04bf8(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_b9744(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::v8_ctor_d4bee(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_091f_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn RunJSInternal_Local_Context(
        this: *mut Self,
        context: Local<Context>,
        source: *const i8,
    ) -> Handle<Object> {
        Utils::OpenHandle_Data_ptr(
            Local::<Value>::op_deref(
                &WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::RunJS_Local_Context_i8_ptr(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    context,
                    source,
                ),
            ) as *const Data,
            false,
        )
    }
}

pub static WithInternalIsolateMixin_d957_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_42f9>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_42f9>> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_42f9>>::internal_dtor_5bed1,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_42f9>>::internal_dtor_5bed1(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_42f9>> {
    #[inline]
    pub unsafe fn internal_dtor_5bed1(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_42f9>::v8_dtor_ddd48(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_42f9>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_c0c5e(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_42f9>::v8_ctor_815ef(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_42f9>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_d957_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_aac1_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_d51d>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_d51d>> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_d51d>>::internal_dtor_77d02,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_d51d>>::internal_dtor_77d02(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_d51d>> {
    #[inline]
    pub unsafe fn internal_dtor_77d02(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_d51d>::v8_dtor_01e18(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_d51d>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_c44e9(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_d51d>::v8_ctor_ab396(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_d51d>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_aac1_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_bc1f_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin<WithIsolateMixin_9c72>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin<WithIsolateMixin_9c72>> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_9c72>>::internal_dtor_1643d,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_9c72>>::internal_dtor_1643d(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_9c72>> {
    #[inline]
    pub unsafe fn internal_dtor_1643d(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_9c72>::v8_dtor_aa248(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_9c72>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_ac255(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_9c72>::v8_ctor_55519(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_9c72>,
        );
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_bc1f_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_4ce3_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin_2fbc>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin_2fbc> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin_2fbc>::internal_dtor_ef304,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin_2fbc>::internal_dtor_ef304(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc> {
    #[inline]
    pub unsafe fn internal_dtor_ef304(this: *mut Self) {
        WithIsolateScopeMixin_2fbc::v8_dtor_ef10f(this as *mut WithIsolateScopeMixin_2fbc);
    }

    #[inline]
    pub unsafe fn internal_ctor_33caa(this: *mut Self) {
        WithIsolateScopeMixin_2fbc::v8_ctor_9327e(this as *mut WithIsolateScopeMixin_2fbc);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_4ce3_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithInternalIsolateMixin_b23e_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_vtable<WithIsolateScopeMixin_2df2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithInternalIsolateMixin_vtable::<WithIsolateScopeMixin_2df2> {
        destroy: WithInternalIsolateMixin::<WithIsolateScopeMixin_2df2>::internal_dtor_7ee10,
        delete: |p0| unsafe {
            WithInternalIsolateMixin::<WithIsolateScopeMixin_2df2>::internal_dtor_7ee10(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithInternalIsolateMixin<WithIsolateScopeMixin_2df2> {
    #[inline]
    pub unsafe fn internal_dtor_7ee10(this: *mut Self) {
        WithIsolateScopeMixin_2df2::v8_dtor_26bb9(this as *mut WithIsolateScopeMixin_2df2);
    }

    #[inline]
    pub unsafe fn internal_ctor_917dc(this: *mut Self) {
        WithIsolateScopeMixin_2df2::v8_ctor_602fa(this as *mut WithIsolateScopeMixin_2df2);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_b23e_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl<TMixin: Copy> WithInternalIsolateMixin<TMixin> {
    #[inline]
    pub unsafe fn factory<T: Copy>(this: *const Self) -> *mut Factory {
        crate::src::execution::isolate::Isolate::factory(Self::isolate::<T, 0>(this))
    }

    #[inline]
    pub unsafe fn isolate<T: Copy, const N: u32>(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin::<WithIsolateMixin<T, N>>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<T, N>>,
        )
    }

    #[inline]
    pub unsafe fn native_context<T: Copy>(this: *const Self) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(
            crate::src::execution::isolate::Isolate::native_context(Self::isolate::<T, 0>(this)),
        )
    }

    #[inline]
    pub unsafe fn RunJS<T: Copy, U: Copy, const N: u32>(this: *mut Self, source: *const i8) -> Handle<T> {
        internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(
            Self::RunJSInternal::<U, N>(this, source),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn RunJSInternal<T: Copy, const N: u32>(this: *mut Self, source: *const i8) -> Handle<Object> {
        Utils::OpenHandle_Data_ptr(
            Local::<Value>::op_deref(&WithIsolateScopeMixin::<WithIsolateMixin<T, N>>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin<T, N>>,
                source,
            )) as *const Data,
            false,
        )
    }

    #[inline]
    pub unsafe fn random_number_generator(this: *const Self) -> *mut RandomNumberGenerator {
        crate::src::execution::isolate::Isolate::random_number_generator(Self::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this))
    }
}

impl WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>> {
    #[inline]
    pub unsafe fn RunJS_Local_Context<T: Copy>(
        this: *mut Self,
        context: Local<Context>,
        source: *const i8,
    ) -> Handle<T> {
        internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::RunJSInternal_Local_Context(this, context, source), SourceLocation::CurrentIfDebug())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin<TMixin> {
    pub base: TMixin,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

pub type TestWithContextAndZone =
    WithZoneMixin<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub delete: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub SetUp: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub TearDown: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub TestBody: unsafe fn(*mut WithZoneMixin<TMixin>),
    pub Setup: unsafe fn(*mut WithZoneMixin<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub type TestWithContextAndZone_vtable =
    WithZoneMixin_vtable<WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub static TestWithContextAndZone_VTABLE: rt::Const<(rt::VTable<TestWithContextAndZone_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithContextAndZone_vtable {
            destroy: TestWithContextAndZone::internal_dtor_1aaf9,
            delete: |p0| unsafe {
                TestWithContextAndZone::internal_dtor_1aaf9(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithContextAndZone {
    #[inline]
    pub unsafe fn internal_dtor_1aaf9(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_dtor_59c8f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_b9332(this: *mut Self) {
        WithContextMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::v8_ctor_6507f(
            this as *mut WithContextMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const TestWithContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static TestWithZone_VTABLE: rt::Const<(rt::VTable<WithZoneMixin_vtable<WithDefaultPlatformMixin<Test>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithDefaultPlatformMixin<Test>> {
            destroy: WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithZoneMixin<WithDefaultPlatformMixin<Test>> {
    #[inline]
    pub unsafe fn internal_dtor_c236d(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestWithZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn internal_ctor_8ea3e(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const TestWithZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static WithZoneMixin_3cb5_VTABLE: rt::Const<(rt::VTable<WithZoneMixin_vtable<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>>, rt::VTable<WithParamInterface_vtable<tuple_ValueType_bool_SharedFlag>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithZoneMixin_vtable::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>> { destroy: WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>::internal_dtor_1b7fc, delete: |p0| unsafe {
        WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>::internal_dtor_1b7fc(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) }, TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) }, TestBody: |p0| rt::pure_virtual(), Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) } } },
    rt::VTable { offset_to_top: -16, type_info: std::ptr::null(), slots: WithParamInterface_vtable::<tuple_ValueType_bool_SharedFlag> { destroy: |p0| unsafe { WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>::internal_dtor_1b7fc((p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>) }, delete: |p0| unsafe {
        WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>::internal_dtor_1b7fc((p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>>);
        rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
    }, _of: std::marker::PhantomData } },
));

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>> {
    #[inline]
    pub unsafe fn internal_dtor_1b7fc(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_3cb5_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithZoneMixin_3cb5_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_dtor_0b68e(
            this as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_80d90(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_bool_SharedFlag>::v8_ctor_466aa(
            this as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_bool_SharedFlag>,
        );
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_3cb5_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithZoneMixin_3cb5_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static WithZoneMixin_9a1a_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_vtable<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>>,
    rt::VTable<WithParamInterface_vtable<tuple_ValueType_SharedFlag>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>> {
            destroy:
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>::internal_dtor_bafcf,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>::internal_dtor_bafcf(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ValueType_SharedFlag> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>::internal_dtor_bafcf(
                    (p0 as *mut u8).sub(16)
                        as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>::internal_dtor_bafcf((p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>>);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>> {
    #[inline]
    pub unsafe fn internal_dtor_bafcf(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_9a1a_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithZoneMixin_9a1a_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_dtor_fdaf3(
            this as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_0f8a4(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam_tuple_ValueType_SharedFlag>::v8_ctor_04764(
            this as *mut WithDefaultPlatformMixin<TestWithParam_tuple_ValueType_SharedFlag>,
        );
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_9a1a_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithZoneMixin_9a1a_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static WithZoneMixin_fd04_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_vtable<WithDefaultPlatformMixin<TestWithParam_AddressType>>>,
    rt::VTable<WithParamInterface_vtable<AddressType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithDefaultPlatformMixin<TestWithParam_AddressType>> {
            destroy: WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_AddressType>>::internal_dtor_4147d,
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_AddressType>>::internal_dtor_4147d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<AddressType> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_AddressType>>::internal_dtor_4147d(
                    (p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_AddressType>>,
                )
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithDefaultPlatformMixin<TestWithParam_AddressType>>::internal_dtor_4147d(
                    (p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_AddressType>>,
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithZoneMixin<WithDefaultPlatformMixin<TestWithParam_AddressType>> {
    #[inline]
    pub unsafe fn internal_dtor_4147d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fd04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_AddressType.vptr =
            &raw const WithZoneMixin_fd04_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_dtor_6aea4(
            this as *mut WithDefaultPlatformMixin<TestWithParam_AddressType>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_8f74b(this: *mut Self) {
        WithDefaultPlatformMixin::<TestWithParam_AddressType>::v8_ctor_d01ab(
            this as *mut WithDefaultPlatformMixin<TestWithParam_AddressType>,
        );
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fd04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_AddressType.vptr =
            &raw const WithZoneMixin_fd04_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static TestWithNativeContextAndZone_VTABLE: rt::Const<(rt::VTable<WithZoneMixin_vtable<TestWithNativeContext>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<TestWithNativeContext> {
            destroy: WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead,
            delete: |p0| unsafe {
                WithZoneMixin::<TestWithNativeContext>::internal_dtor_28ead(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithZoneMixin<TestWithNativeContext> {
    #[inline]
    pub unsafe fn internal_dtor_28ead(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn internal_ctor_68185(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub static WithZoneMixin_fcdb_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_vtable<WithInternalIsolateMixin_3017>>,
    rt::VTable<WithParamInterface_vtable<CompileType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_vtable::<WithInternalIsolateMixin_3017> {
            destroy: WithZoneMixin::<WithInternalIsolateMixin_3017>::internal_dtor_f7245,
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin_3017>::internal_dtor_f7245(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -16,
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<CompileType> {
            destroy: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin_3017>::internal_dtor_f7245(
                    (p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithInternalIsolateMixin_3017>
                )
            },
            delete: |p0| unsafe {
                WithZoneMixin::<WithInternalIsolateMixin_3017>::internal_dtor_f7245(
                    (p0 as *mut u8).sub(16) as *mut WithZoneMixin<WithInternalIsolateMixin_3017>
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl WithZoneMixin<WithInternalIsolateMixin_3017> {
    #[inline]
    pub unsafe fn internal_dtor_f7245(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fcdb_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithZoneMixin_fcdb_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithInternalIsolateMixin_3017::internal_dtor_9d43a(this as *mut WithInternalIsolateMixin_3017);
    }

    #[inline]
    pub unsafe fn internal_ctor_6a75e(this: *mut Self) {
        WithInternalIsolateMixin_3017::internal_ctor_63d76(this as *mut WithInternalIsolateMixin_3017);
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fcdb_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithZoneMixin_fcdb_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

pub type TestWithIsolateAndZone =
    WithZoneMixin<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub type TestWithIsolateAndZone_vtable =
    WithZoneMixin_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>>;

pub static TestWithIsolateAndZone_VTABLE: rt::Const<(rt::VTable<TestWithIsolateAndZone_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZone_vtable {
            destroy: TestWithIsolateAndZone::internal_dtor_8de5d,
            delete: |p0| unsafe {
                TestWithIsolateAndZone::internal_dtor_8de5d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn internal_dtor_8de5d(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_19131(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl<TMixin: Copy> WithZoneMixin<TMixin> {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

/// For GTest.
#[inline]
pub unsafe fn PrintTo_Tagged_Object(o: Tagged_Object, os: *mut ostream) {
    ostream::op_shl_void_ptr(os, o.base.ptr() as *mut rt::c_void);
}

#[inline]
pub unsafe fn PrintTo(o: Tagged_Smi, os: *mut ostream) {
    ostream::op_shl_void_ptr(os, o.base.ptr() as *mut rt::c_void);
}

#[inline]
pub unsafe fn AsciiToTwoByteString(source: *const i8) -> *mut u16 {
    let array_length: usize = rt::strlen(source).wrapping_add(1);
    let converted = NewArray::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn AsciiToTwoByteString_u16_ptr(source: *const u16, length_out: *mut usize) -> *mut u16 {
    let array_length = char_traits_u16::length(source).wrapping_add(1);
    let converted = NewArray::<u16>(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i);
    }
    if !length_out.is_null() {
        *length_out = array_length.wrapping_sub(1);
    }
    converted
}

#[inline]
pub unsafe fn MakeName(
    isolate: *mut crate::src::execution::isolate::Isolate,
    str_: *const i8,
    suffix: i32,
) -> DirectHandle<String_> {
    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName_Isolate_ptr(isolate, str_, suffix)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTransitionsAccessor {
    pub base: TransitionsAccessor,
}

impl TestTransitionsAccessor {
    #[inline]
    pub unsafe fn new(isolate: *mut crate::src::execution::isolate::Isolate, map: DirectHandle<Map>) -> Self {
        Self { base: TransitionsAccessor::new(isolate, map.internal_op_deref_const_6bcd5(), false) }
    }

    /// Expose internals for tests.
    #[inline]
    pub unsafe fn IsUninitializedEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) == TransitionsAccessor::kUninitialized
    }

    #[inline]
    pub unsafe fn IsWeakRefEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) == TransitionsAccessor::kWeakRef
    }

    #[inline]
    pub unsafe fn IsFullTransitionArrayEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) == TransitionsAccessor::kFullTransitionArray
    }

    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { TransitionsAccessor::Capacity(this as *mut TransitionsAccessor) }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> internal_Tagged_c3d49<TransitionArray, Tagged_HeapObject> {
        TransitionsAccessor::transitions(this as *mut TransitionsAccessor)
    }
}

/// Helper class that allows to write tests in a slot size independent manner.
/// Use helper.slot(X) to get X'th slot identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorHelper {
    pub vector_: Handle<FeedbackVector>,
    pub slots_: vector_FeedbackSlot,
}

impl rt::Destroy for FeedbackVectorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackVectorHelper) { FeedbackVectorHelper::dtor(this) }
}

impl FeedbackVectorHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_FeedbackSlot::__Cr_dtor_6810b(&raw mut (*this).slots_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, vector: Handle<FeedbackVector>) {
        (*this).vector_ = vector;
        (*this).slots_ = vector_FeedbackSlot::new();
        let slot_count = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FeedbackVector::length(
            vector.internal_op_arrow_const_e867b().op_arrow(),
        ));
        vector_FeedbackSlot::__Cr_reserve_usize_4df19(&raw mut (*this).slots_, slot_count as usize);
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut iter = FeedbackMetadataIterator::new_Tagged_FeedbackMetadata(
            FeedbackVector::metadata(vector.internal_op_arrow_const_e867b().op_arrow()),
            no_gc,
        );
        while FeedbackMetadataIterator::HasNext(&raw const iter) {
            let slot = FeedbackMetadataIterator::Next(&raw mut iter);
            vector_FeedbackSlot::__Cr_push_back_T_7444b(&raw mut (*this).slots_, slot);
        }
    }

    #[inline]
    pub unsafe fn vector(this: *mut Self) -> DirectHandle<FeedbackVector> {
        DirectHandle::<FeedbackVector>::internal_new_T_674_f08ef((*this).vector_)
    }

    /// Returns slot identifier by numerical index.
    #[inline]
    pub unsafe fn slot(this: *const Self, index: i32) -> FeedbackSlot {
        *vector_FeedbackSlot::op_index_const(&raw const (*this).slots_, index as usize)
    }

    /// Returns the number of slots in the feedback vector.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { vector_FeedbackSlot::size(&raw const (*this).slots_) as i32 }
}

pub unsafe fn NewFeedbackVector_FeedbackVectorSpec(
    isolate: *mut crate::src::execution::isolate::Isolate,
    spec_: *mut FeedbackVectorSpec,
) -> Handle<FeedbackVector> {
    FeedbackVector::NewForTesting(isolate, spec_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeCodeEventLogger {
    pub base: CodeEventLogger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FakeCodeEventLogger_vtable {
    pub destroy: unsafe fn(*mut FakeCodeEventLogger),
    pub delete: unsafe fn(*mut FakeCodeEventLogger),
    pub CodeCreateEvent: unsafe fn(*mut FakeCodeEventLogger, LogEventListener_CodeTag, usize, *const i8),
    pub CodeCreateEvent_2: unsafe fn(*mut FakeCodeEventLogger, LogEventListener_CodeTag, usize, usize),
    pub CodeCreateEvent_3: unsafe fn(*mut FakeCodeEventLogger, LogEventListener_CodeTag, usize, usize, usize),
    pub CodeCreateEvent_4: unsafe fn(*mut FakeCodeEventLogger, LogEventListener_CodeTag, usize, usize, usize, i32, i32),
    pub CodeCreateEvent_5: unsafe fn(
        *mut FakeCodeEventLogger,
        LogEventListener_CodeTag,
        *const WasmCode,
        base_Vector_d161b<i8>,
        basic_string_view<i8, char_traits_i8>,
        i32,
        i32,
    ),
    pub CallbackEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub GetterCallbackEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub SetterCallbackEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub RegExpCodeCreateEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize, u32),
    pub CodeMoveEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub BytecodeMoveEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub SharedFunctionInfoMoveEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub NativeContextMoveEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub CodeMovingGCEvent: unsafe fn(*mut FakeCodeEventLogger),
    pub CodeDisableOptEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize),
    pub CodeDeoptEvent: unsafe fn(*mut FakeCodeEventLogger, usize, DeoptimizeKind, usize, i32),
    pub CodeDependencyChangeEvent: unsafe fn(*mut FakeCodeEventLogger, usize, usize, *const i8),
    pub WeakCodeClearEvent: unsafe fn(*mut FakeCodeEventLogger),
    pub is_listening_to_code_events: unsafe fn(*mut FakeCodeEventLogger) -> bool,
    pub allows_code_compaction: unsafe fn(*mut FakeCodeEventLogger) -> bool,
    pub LogRecordedBuffer: unsafe fn(*mut FakeCodeEventLogger, usize, usize, *const i8, usize),
    pub LogRecordedBuffer_2: unsafe fn(*mut FakeCodeEventLogger, *const WasmCode, *const i8, usize),
}

impl rt::Destroy for FakeCodeEventLogger {
    #[inline(always)]
    unsafe fn destroy(this: *mut FakeCodeEventLogger) { FakeCodeEventLogger::dtor(this) }
}

pub static FakeCodeEventLogger_VTABLE: rt::Const<(rt::VTable<FakeCodeEventLogger_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FakeCodeEventLogger_vtable {
            destroy: FakeCodeEventLogger::dtor,
            delete: |p0| unsafe {
                FakeCodeEventLogger::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CodeCreateEvent: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::CodeCreateEvent(p0 as *mut CodeEventLogger, p1, rt::same_bytes(p2), p3)
            },
            CodeCreateEvent_2: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::CodeCreateEvent_DirectHandle_Name(
                    p0 as *mut CodeEventLogger,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            CodeCreateEvent_3: |p0, p1, p2, p3, p4| unsafe {
                CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__dbead(
                    p0 as *mut CodeEventLogger,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            CodeCreateEvent_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CodeEventLogger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__ae25f(
                    p0 as *mut CodeEventLogger,
                    p1,
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                    p5,
                    p6,
                )
            },
            CodeCreateEvent_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
                CodeEventLogger::CodeCreateEvent_WasmCode_ptr(p0 as *mut CodeEventLogger, p1, p2, p3, p4, p5, p6)
            },
            CallbackEvent: |p0, p1, p2| unsafe {
                CodeEventLogger::CallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            GetterCallbackEvent: |p0, p1, p2| unsafe {
                CodeEventLogger::GetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            SetterCallbackEvent: |p0, p1, p2| unsafe {
                CodeEventLogger::SetterCallbackEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
            },
            RegExpCodeCreateEvent: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::RegExpCodeCreateEvent(
                    p0 as *mut CodeEventLogger,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            CodeMoveEvent: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::CodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            BytecodeMoveEvent: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::BytecodeMoveEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            SharedFunctionInfoMoveEvent: |p0, p1, p2| unsafe {
                CodeEventLogger::SharedFunctionInfoMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
            },
            NativeContextMoveEvent: |p0, p1, p2| unsafe {
                CodeEventLogger::NativeContextMoveEvent(p0 as *mut CodeEventLogger, p1, p2)
            },
            CodeMovingGCEvent: |p0| unsafe { CodeEventLogger::CodeMovingGCEvent(p0 as *mut CodeEventLogger) },
            CodeDisableOptEvent: |p0, p1, p2| unsafe {
                FakeCodeEventLogger::CodeDisableOptEvent(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            CodeDeoptEvent: |p0, p1, p2, p3, p4| unsafe {
                CodeEventLogger::CodeDeoptEvent(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2, p3, p4)
            },
            CodeDependencyChangeEvent: |p0, p1, p2, p3| unsafe {
                CodeEventLogger::CodeDependencyChangeEvent(
                    p0 as *mut CodeEventLogger,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            WeakCodeClearEvent: |p0| unsafe { CodeEventLogger::WeakCodeClearEvent(p0 as *mut CodeEventLogger) },
            is_listening_to_code_events: |p0| unsafe {
                CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
            },
            allows_code_compaction: |p0| unsafe {
                LogEventListener::allows_code_compaction(p0 as *mut LogEventListener)
            },
            LogRecordedBuffer: |p0, p1, p2, p3, p4| unsafe {
                FakeCodeEventLogger::LogRecordedBuffer_Tagged_AbstractCode(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    p3,
                    p4,
                )
            },
            LogRecordedBuffer_2: FakeCodeEventLogger::LogRecordedBuffer,
        },
    },));

impl FakeCodeEventLogger {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeEventLogger::dtor(this as *mut CodeEventLogger); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        CodeEventLogger::ctor(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = &raw const FakeCodeEventLogger_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn CodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
    ) {
    }

    #[inline]
    pub unsafe fn BytecodeMoveEvent(
        this: *mut Self,
        from: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
        to: internal_Tagged_c3d49<BytecodeArray, Tagged_HeapObject>,
    ) {
    }

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: internal_Tagged_c3d49<AbstractCode, Tagged_HeapObject>,
        maybe_shared: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
    }

    #[inline]
    pub unsafe fn LogRecordedBuffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashKeyStore {
    pub mutex_: Mutex,
    pub entries_: unordered_map_string_unique_ptr_Entry,
}

impl rt::Destroy for CrashKeyStore {
    #[inline(always)]
    unsafe fn destroy(this: *mut CrashKeyStore) { CrashKeyStore::dtor(this) }
}

impl CrashKeyStore {
    #[inline]
    pub unsafe fn ValueForKey(ret: *mut string, this: *const Self, name: *const string) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        let it =
            unordered_map_string_unique_ptr_Entry::__Cr_find_string_ref_const_50d79(&raw const (*this).entries_, name);
        rt::check!(
            !__Cr_op_eq_T_T_7a4cb::<string, unique_ptr_Entry>(
                it,
                unordered_map_string_unique_ptr_Entry::end_const(&raw const (*this).entries_)
            ),
            V8_Fatal,
            c"it != entries_.end()"
        );
        rt::check!(!(*it.op_arrow()).second.get().is_null(), V8_Fatal, c"(it->second.get()) != nullptr");
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*(*it.op_arrow()).second.op_arrow()).value);
    }

    #[inline]
    pub unsafe fn HasKey(this: *const Self, name: *const string) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        !__Cr_op_eq_T_T_7a4cb::<string, unique_ptr_Entry>(
            unordered_map_string_unique_ptr_Entry::__Cr_find_string_ref_const_50d79(&raw const (*this).entries_, name),
            unordered_map_string_unique_ptr_Entry::end_const(&raw const (*this).entries_),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        unordered_map_string_unique_ptr_Entry::size(&raw const (*this).entries_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CrashKeyStore_Entry {
    pub size: CrashKeySize,
    pub value: string,
}

impl CrashKeyStore_Entry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { string::ctor(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).value); }
}
