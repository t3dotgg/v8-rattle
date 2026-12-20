// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/test-utils.cc, test/unittests/test-utils.h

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
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Integer, PropertyCallbackInfo_Value,
};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_Data, Local_External, Local_FunctionTemplate, Local_Number, Local_Object,
    Local_Signature, Local_String_, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value,
    v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::include::v8_platform::Platform;
use crate::include::v8_primitive::{
    Number, String_, String__ExternalOneByteStringResource, String__ExternalStringResourceBase,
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
use crate::include::v8_template::{FunctionTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__string::char_traits::char_traits_u16;
use crate::lib::span::span_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_set::unordered_set_string;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::{PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck, SafeHeapObjectSize};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::Vector_const_i8;
use crate::src::builtins::copies::lib::map::map_string_i32;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{DeoptimizeKind, NEW_SPACE, OLD_SPACE, garbage_collection_reason};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_CppHeap_ec652, __Cr_unique_ptr_Platform_41566, __Cr_unique_ptr_TracingController_f7ec3,
    unique_ptr_Allocator,
};
use crate::src::copies::lib::array::array_i8_128;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_AbstractCode, DirectHandle_FeedbackVector, DirectHandle_JSAny, DirectHandle_JSFunction,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_NativeContext, DirectHandle_Object,
    DirectHandle_SharedFunctionInfo, DirectHandle_String_, Handle_FeedbackVector, Handle_HeapObject, Handle_JSArray,
    Handle_JSBoundFunction, Handle_JSFunction, Handle_JSObject, Handle_JSPromise, Handle_JSProxy, Handle_JSReceiver,
    Handle_JSRegExp, Handle_Object, Handle_Smi, Handle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_SharedFunctionInfo;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{NewDefaultPlatform, PumpMessageLoop};
use crate::src::logging::code_events::{LogEventListener, LogEventListener_CodeTag};
use crate::src::logging::log::CodeEventLogger;
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Handle, Cast_JSArray_Object_Handle, Cast_JSFunction_Object_DirectHandle,
    Cast_JSFunction_Object_Handle, Cast_JSObject_Object_Handle, Cast_JSPromise_Object_Handle,
    Cast_JSReceiver_Object_Handle, Cast_JSRegExp_Object_Handle, Cast_Object_Object_Handle, Cast_Smi_Object_Handle,
    Cast_String__Object_Handle,
};
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackVector, FeedbackVectorSpec};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{
    Tagged_AbstractCode, Tagged_BytecodeArray, Tagged_InstructionStream, Tagged_Object, Tagged_Smi,
    Tagged_TransitionArray,
};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::utils::allocation::NewArray_u16;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::api::interceptor_unittest::InterceptorData;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_Entry_0, make_unique_map_string_i32_0, op_eq_Entry_default_delete_Entry, unique_ptr_Entry,
    unique_ptr_map_string_i32,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    get_0_a937, get_0_const_string_unique_ptr_Entry, get_1_b7d5, get_1_const_string_unique_ptr_Entry,
    pair_const_string_unique_ptr_Entry,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_FeedbackSlot;
use crate::test_::unittests::copies::lib::unordered_map::{
    __hash_map_const_iterator_adad, __hash_map_iterator_bca2, op_eq___hash_map_const_iterator_adad_ref,
    op_eq___hash_map_iterator_bca2_ref, unordered_map_string_unique_ptr_Entry,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_4e15, CmpEQImpl_65f4};
use crate::test_::unittests::copies::src::objects::casting::{
    Cast_JSBoundFunction_Object_Handle, Cast_JSProxy_Object_Handle,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    TestWithParam_AddressType, TestWithParam_CompileType, TestWithParam_tuple_ValueType_SharedFlag,
    TestWithParam_tuple_ValueType_bool_SharedFlag, WithParamInterface_AddressType_vtable,
    WithParamInterface_CompileType_vtable, WithParamInterface_tuple_ValueType_SharedFlag_vtable,
    WithParamInterface_tuple_ValueType_bool_SharedFlag_vtable,
};
use crate::test_::unittests::execution::microtask_queue_unittest::WithFinalizationRegistryMixin_TestWithIsolate;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform, WithCppHeapWithCustomSpace_TestWithPlatform,
};
use crate::test_::unittests::heap::heap_utils::{
    TestWithHeapInternals, WithCppHeap_7f58, WithCppHeap_TestWithPlatform, WithCppHeap_bc90, WithCppHeap_c5ff,
    WithHeapInternals_1c1e, WithHeapInternals_bd92, WithHeapInternals_c6dd, WithHeapInternals_e674,
    WithHeapInternals_f0e5,
};
use crate::test_::unittests::heap::memory_measurement_unittest::WithMockPlatformMixin_TestWithPlatform;
use crate::test_::unittests::heap::shared_heap_unittest::WithEmptySharedHeapFlagsMixin_Test;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin_Test;
use crate::test_::unittests::libplatform::single_threaded_default_platform_unittest::WithSingleThreadedDefaultPlatformMixin_Test;
use crate::test_::unittests::wasm::wasm_metrics_unittest::WithMockPlatformMixin_WasmUninitializedTestBase;
use crate::test_::unittests::wasm::wasm_runner::WasmUninitializedTestBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

// counter_lookup_callback doesn't pass through any state information about
// the current Isolate, so we have to store the current counter map somewhere.
// Fortunately tests run serially, so we can just store it in a static global.
pub static kCurrentCounterMap: rt::Global<*mut map_string_i32> =
    rt::Global::new(std::ptr::null_mut::<map_string_i32>());

pub static IsolateWrapper_cpp_heap_: rt::Global<__Cr_unique_ptr_CppHeap_ec652> = rt::Global::zeroed();

pub unsafe fn start_IsolateWrapper_cpp_heap_() { rt::at_exit(IsolateWrapper_cpp_heap_.p()); }

impl IsolateWrapper {
    pub unsafe fn ctor(this: *mut Self, counters_mode: CountersMode, use_statically_set_cpp_heap: bool) {
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
            ArrayBuffer_Allocator::NewDefaultAllocator(),
        );
        (*this).counter_map_ = unique_ptr_map_string_i32::new_default_delete_map_string_i32_0();
        rt::check!((*kCurrentCounterMap.p()).is_null(), V8_Fatal, c"(kCurrentCounterMap) == nullptr");
        rt::large!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = (*this).array_buffer_allocator_.get();
        if use_statically_set_cpp_heap {
            (*create_params).cpp_heap = __Cr_unique_ptr_CppHeap_ec652::release(IsolateWrapper_cpp_heap_.p());
        }
        if counters_mode as i32 == kEnableCounters as i32 {
            unique_ptr_map_string_i32::op_assign(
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
            map_string_i32::op_index(*kCurrentCounterMap.p(), {
                string::ctor_0(t_1.p(), name, rt::zeroed!(allocator_i8));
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
            let _cmp = CmpEQImpl_4e15(*kCurrentCounterMap.p(), (*this).counter_map_.get());
            rt::check!(_cmp, V8_Fatal, c"kCurrentCounterMap == counter_map_.get()");
            *kCurrentCounterMap.p() = std::ptr::null_mut::<map_string_i32>();
        } else {
            rt::check!((*kCurrentCounterMap.p()).is_null(), V8_Fatal, c"(kCurrentCounterMap) == nullptr");
        }
        unique_ptr_map_string_i32::dtor(&raw mut (*this).counter_map_);
        unique_ptr_Allocator::dtor(&raw mut (*this).array_buffer_allocator_);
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
        let _cmp = CmpEQImpl_65f4(this, *g_current_crash_key_store.p());
        rt::check!(_cmp, V8_Fatal, c"this == g_current_crash_key_store");
        crate::include::v8_initialization::V8::SetCrashKeyCallbacks(None, None);
        *g_current_crash_key_store.p() = std::ptr::null_mut::<Self>();
        unordered_map_string_unique_ptr_Entry::dtor(&raw mut (*this).entries_);
        Mutex::dtor(&raw mut (*this).mutex_);
    }

    // static
    pub unsafe fn AllocateCallback(key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        rt::check!(!(*g_current_crash_key_store.p()).is_null(), V8_Fatal, c"(g_current_crash_key_store) != nullptr");
        Self::AllocateKey(*g_current_crash_key_store.p(), key, size)
    }

    // static
    pub unsafe fn SetCallback(crash_key: *mut rt::c_void, value: string_view) {
        rt::check!(!(*g_current_crash_key_store.p()).is_null(), V8_Fatal, c"(g_current_crash_key_store) != nullptr");
        Self::SetValue(*g_current_crash_key_store.p(), crash_key, value);
    }

    pub unsafe fn KeyNames(ret: *mut unordered_set_string, this: *const Self) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        *ret = unordered_set_string::__Cr_new_ceb98();
        let _names = rt::guard(ret);
        unordered_set_string::reserve(ret, unordered_map_string_unique_ptr_Entry::size(&raw const (*this).entries_));
        let mut begin_1 = unordered_map_string_unique_ptr_Entry::begin_const(&raw const (*this).entries_);
        let end_1 = unordered_map_string_unique_ptr_Entry::end_const(&raw const (*this).entries_);
        while !op_eq___hash_map_const_iterator_adad_ref(begin_1, end_1) {
            let parts: *const pair_const_string_unique_ptr_Entry = begin_1.op_deref();
            let name: *const string = get_0_const_string_unique_ptr_Entry(parts);
            let unused: *const unique_ptr_Entry = get_1_const_string_unique_ptr_Entry(parts);
            unordered_set_string::__Cr_insert_string_ref_26f79(ret, name);
            __hash_map_const_iterator_adad::op_inc(&raw mut begin_1);
        }
        _names.forget();
    }

    pub unsafe fn AllocateKey(this: *mut Self, mut key: *const i8, size: CrashKeySize) -> *mut rt::c_void {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let mut parts = unordered_map_string_unique_ptr_Entry::emplace_i8_ptr_ref_mutrtcvoid(
            &raw mut (*this).entries_,
            &raw mut key,
            &mut std::ptr::null_mut::<rt::c_void>(),
        );
        let it: *mut __hash_map_iterator_bca2 = get_0_a937(&raw mut parts);
        let inserted: *mut bool = get_1_b7d5(&raw mut parts);
        if *inserted || op_eq_Entry_default_delete_Entry((*(*it).op_arrow()).second, std::ptr::null_mut::<rt::c_void>())
        {
            {
                rt::temp!(t_2, unique_ptr_Entry);
                *t_2.p() = make_unique_Entry_0();
                let a_1 = t_2.live();
                unique_ptr_Entry::op_assign(&raw mut (*(*it).op_arrow()).second, a_1)
            };
        }
        let entry_ptr: *mut CrashKeyStore_Entry = (*(*it).op_arrow()).second.get();
        (*entry_ptr).size = size;
        string::clear(&raw mut (*entry_ptr).value);
        entry_ptr as *mut rt::c_void
    }

    pub unsafe fn SetValue(this: *mut Self, crash_key: *mut rt::c_void, value: string_view) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let entry = crash_key as *mut CrashKeyStore_Entry;
        let mut found: bool = false;
        let mut begin_1 = unordered_map_string_unique_ptr_Entry::begin(&raw mut (*this).entries_);
        let end_1 = unordered_map_string_unique_ptr_Entry::end(&raw mut (*this).entries_);
        while !op_eq___hash_map_iterator_bca2_ref(begin_1, end_1) {
            let parts: *const pair_const_string_unique_ptr_Entry = begin_1.op_deref();
            let name: *const string = get_0_const_string_unique_ptr_Entry(parts);
            let entry_holder: *const unique_ptr_Entry = get_1_const_string_unique_ptr_Entry(parts);
            if (*entry_holder).get() == entry {
                found = true;
                break;
            }
            __hash_map_iterator_bca2::op_inc(&raw mut begin_1);
        }
        rt::check!(found, V8_Fatal, c"found");
        string::assign___wrap_iter_const_i8_ptr_0(
            &raw mut (*entry).value,
            value.__Cr_begin_const_61e5c(),
            value.__Cr_end_const_25be7(),
        );
    }
}

// This tag value has been picked arbitrarily between 0 and
// V8_EXTERNAL_POINTER_TAG_COUNT.
pub const kTestConfigTag: u16 = 14;

// Used for wrapping passing raw pointers to Api callbacks.
pub unsafe fn MakeData(isolate: *mut Isolate, pointer: *mut rt::c_void) -> Local_External {
    External::New(isolate, pointer, kTestConfigTag)
}

// Unwraps raw pointer passed to Api callbacks.
pub unsafe fn GetData_InterceptorData_a6fc(info: *const FunctionCallbackInfo_Value) -> *mut InterceptorData {
    let data = FunctionCallbackInfo_Value::DataV2(info);
    External::Value(External::Cast(Local_Data::op_deref(&raw const data)), kTestConfigTag) as *mut InterceptorData
}

pub unsafe fn GetData_InterceptorData_e164(info: *const PropertyCallbackInfo_Integer) -> *mut InterceptorData {
    let data = PropertyCallbackInfo_Integer::DataV2(info);
    External::Value(External::Cast(Local_Data::op_deref(&raw const data)), kTestConfigTag) as *mut InterceptorData
}

pub unsafe fn GetData_InterceptorData_ba6b(info: *const PropertyCallbackInfo_Value) -> *mut InterceptorData {
    let data = PropertyCallbackInfo_Value::DataV2(info);
    External::Value(External::Cast(Local_Data::op_deref(&raw const data)), kTestConfigTag) as *mut InterceptorData
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform {
    pub base: Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut TestWithPlatform),
    pub delete: unsafe fn(*mut TestWithPlatform),
    pub SetUp: unsafe fn(*mut TestWithPlatform),
    pub TearDown: unsafe fn(*mut TestWithPlatform),
    pub TestBody: unsafe fn(*mut TestWithPlatform),
    pub Setup: unsafe fn(*mut TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithPlatform_VTABLE: rt::Const<(rt::VTable<TestWithPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithPlatform_vtable {
        destroy: TestWithPlatform::dtor,
        delete: |p0| unsafe {
            TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_356f {
    pub base: TestWithParam_tuple_ValueType_bool_SharedFlag,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_356f_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_356f),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_356f),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_356f),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_356f),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_356f),
    pub Setup: unsafe fn(*mut WithDefaultPlatformMixin_356f) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_356f_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_356f_vtable>,
    rt::VTable<WithParamInterface_tuple_ValueType_bool_SharedFlag_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_356f_vtable {
            destroy: WithDefaultPlatformMixin_356f::dtor,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_356f::dtor(p0);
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
        slots: WithParamInterface_tuple_ValueType_bool_SharedFlag_vtable {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin_356f::dtor((p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_356f)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_356f::dtor((p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_356f);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_cf04 {
    pub base: TestWithParam_tuple_ValueType_SharedFlag,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_cf04_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_cf04),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_cf04),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_cf04),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_cf04),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_cf04),
    pub Setup: unsafe fn(*mut WithDefaultPlatformMixin_cf04) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_cf04_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_cf04_vtable>,
    rt::VTable<WithParamInterface_tuple_ValueType_SharedFlag_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_cf04_vtable {
            destroy: WithDefaultPlatformMixin_cf04::dtor,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_cf04::dtor(p0);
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
        slots: WithParamInterface_tuple_ValueType_SharedFlag_vtable {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin_cf04::dtor((p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_cf04)
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_cf04::dtor((p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_cf04);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_TestWithParam_AddressType {
    pub base: TestWithParam_AddressType,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_TestWithParam_AddressType_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType),
    pub Setup:
        unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_AddressType) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_TestWithParam_AddressType_vtable>,
    rt::VTable<WithParamInterface_AddressType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_TestWithParam_AddressType_vtable {
            destroy: WithDefaultPlatformMixin_TestWithParam_AddressType::dtor,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_AddressType::dtor(p0);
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
        slots: WithParamInterface_AddressType_vtable {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_AddressType::dtor(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_TestWithParam_AddressType
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_AddressType::dtor(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_TestWithParam_AddressType
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_TestWithParam_CompileType {
    pub base: TestWithParam_CompileType,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_TestWithParam_CompileType_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType),
    pub Setup:
        unsafe fn(*mut WithDefaultPlatformMixin_TestWithParam_CompileType) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_TestWithParam_CompileType_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_TestWithParam_CompileType_vtable {
            destroy: WithDefaultPlatformMixin_TestWithParam_CompileType::dtor,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_CompileType::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_CompileType::dtor(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_TestWithParam_CompileType
                )
            },
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_TestWithParam_CompileType::dtor(
                    (p0 as *mut u8).sub(16) as *mut WithDefaultPlatformMixin_TestWithParam_CompileType
                );
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test {
    pub base: WithModuleFeatureFlagsMixin_Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test),
    pub Setup: unsafe fn(
        *mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_vtable {
        destroy: WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test::dtor,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithPlatform {
    pub base: WithJSSharedMemoryFeatureFlagsMixin_Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithPlatform_vtable {
    pub destroy: unsafe fn(*mut TestJSSharedMemoryWithPlatform),
    pub delete: unsafe fn(*mut TestJSSharedMemoryWithPlatform),
    pub SetUp: unsafe fn(*mut TestJSSharedMemoryWithPlatform),
    pub TearDown: unsafe fn(*mut TestJSSharedMemoryWithPlatform),
    pub TestBody: unsafe fn(*mut TestJSSharedMemoryWithPlatform),
    pub Setup: unsafe fn(*mut TestJSSharedMemoryWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestJSSharedMemoryWithPlatform_VTABLE: rt::Const<(rt::VTable<TestJSSharedMemoryWithPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestJSSharedMemoryWithPlatform_vtable {
            destroy: TestJSSharedMemoryWithPlatform::dtor,
            delete: |p0| unsafe {
                TestJSSharedMemoryWithPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_4816 {
    pub base: WithShadowRealmFeatureFlagsMixin_Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_4816_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_4816),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_4816),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_4816),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_4816),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_4816),
    pub Setup: unsafe fn(*mut WithDefaultPlatformMixin_4816) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_4816_VTABLE: rt::Const<(rt::VTable<WithDefaultPlatformMixin_4816_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithDefaultPlatformMixin_4816_vtable {
            destroy: WithDefaultPlatformMixin_4816::dtor,
            delete: |p0| unsafe {
                WithDefaultPlatformMixin_4816::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test {
    pub base: WithSmallHeapFlagsMixin_Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_vtable {
    pub destroy: unsafe fn(*mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test),
    pub delete: unsafe fn(*mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test),
    pub SetUp: unsafe fn(*mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test),
    pub TearDown: unsafe fn(*mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test),
    pub TestBody: unsafe fn(*mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test),
    pub Setup: unsafe fn(
        *mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE: rt::Const<(
    rt::VTable<WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_vtable {
        destroy: WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test::dtor,
        delete: |p0| unsafe {
            WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestPlatform {
    pub base: WithEmptySharedHeapFlagsMixin_Test,
    pub platform_: __Cr_unique_ptr_Platform_41566,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedHeapEmptyTestPlatform_vtable {
    pub destroy: unsafe fn(*mut SharedHeapEmptyTestPlatform),
    pub delete: unsafe fn(*mut SharedHeapEmptyTestPlatform),
    pub SetUp: unsafe fn(*mut SharedHeapEmptyTestPlatform),
    pub TearDown: unsafe fn(*mut SharedHeapEmptyTestPlatform),
    pub TestBody: unsafe fn(*mut SharedHeapEmptyTestPlatform),
    pub Setup: unsafe fn(*mut SharedHeapEmptyTestPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SharedHeapEmptyTestPlatform_VTABLE: rt::Const<(rt::VTable<SharedHeapEmptyTestPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedHeapEmptyTestPlatform_vtable {
            destroy: SharedHeapEmptyTestPlatform::dtor,
            delete: |p0| unsafe {
                SharedHeapEmptyTestPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_356f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_tuple_ValueType_bool_SharedFlag::ctor(this as *mut TestWithParam_tuple_ValueType_bool_SharedFlag);
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_356f_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_356f_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_cf04 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_tuple_ValueType_SharedFlag::ctor(this as *mut TestWithParam_tuple_ValueType_SharedFlag);
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_TestWithParam_AddressType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_AddressType::ctor(this as *mut TestWithParam_AddressType);
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_AddressType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_TestWithParam_CompileType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithParam_CompileType::ctor(this as *mut TestWithParam_CompileType);
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_CompileType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.1.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithModuleFeatureFlagsMixin_Test::ctor(this as *mut WithModuleFeatureFlagsMixin_Test);
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithJSSharedMemoryFeatureFlagsMixin_Test::ctor(this as *mut WithJSSharedMemoryFeatureFlagsMixin_Test);
        (*this).base.base.vptr = &raw const TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_4816 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithShadowRealmFeatureFlagsMixin_Test::ctor(this as *mut WithShadowRealmFeatureFlagsMixin_Test);
        (*this).base.base.vptr = &raw const WithDefaultPlatformMixin_4816_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithSmallHeapFlagsMixin_Test::ctor(this as *mut WithSmallHeapFlagsMixin_Test);
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithEmptySharedHeapFlagsMixin_Test::ctor(this as *mut WithEmptySharedHeapFlagsMixin_Test);
        (*this).base.base.vptr = &raw const SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).platform_ = __Cr_unique_ptr_Platform_41566::new_default_delete_Platform_0();
        __Cr_unique_ptr_Platform_41566::op_assign(
            &raw mut (*this).platform_,
            &mut rt::scoped(NewDefaultPlatform(
                0,
                idle_task_support::kEnabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
                priority_mode::kDontApply,
            ))
            .0,
        );
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        V8::InitializePlatformForTesting((*this).platform_.get());
        // Allow changing flags in unit tests.
        // TODO(12887): Fix tests to avoid changing flag values after
        // initialization.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).freeze_flags_after_init, false);
        crate::include::v8_initialization::V8::Initialize();
    }
}

impl TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        Test::dtor(this as *mut Test);
    }
}

impl WithDefaultPlatformMixin_356f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_356f_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_356f_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        TestWithParam_tuple_ValueType_bool_SharedFlag::dtor(this as *mut TestWithParam_tuple_ValueType_bool_SharedFlag);
    }
}

impl WithDefaultPlatformMixin_cf04 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Test.vptr = &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithDefaultPlatformMixin_cf04_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        TestWithParam_tuple_ValueType_SharedFlag::dtor(this as *mut TestWithParam_tuple_ValueType_SharedFlag);
    }
}

impl WithDefaultPlatformMixin_TestWithParam_AddressType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_AddressType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_AddressType_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        TestWithParam_AddressType::dtor(this as *mut TestWithParam_AddressType);
    }
}

impl WithDefaultPlatformMixin_TestWithParam_CompileType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Test.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_CompileType.vptr =
            &raw const WithDefaultPlatformMixin_TestWithParam_CompileType_VTABLE.0.1.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        TestWithParam_CompileType::dtor(this as *mut TestWithParam_CompileType);
    }
}

impl WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        WithModuleFeatureFlagsMixin_Test::dtor(this as *mut WithModuleFeatureFlagsMixin_Test);
    }
}

impl TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        WithJSSharedMemoryFeatureFlagsMixin_Test::dtor(this as *mut WithJSSharedMemoryFeatureFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin_4816 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithDefaultPlatformMixin_4816_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        WithShadowRealmFeatureFlagsMixin_Test::dtor(this as *mut WithShadowRealmFeatureFlagsMixin_Test);
    }
}

impl WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        WithSmallHeapFlagsMixin_Test::dtor(this as *mut WithSmallHeapFlagsMixin_Test);
    }
}

impl SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        rt::check!(!(*this).platform_.get().is_null(), V8_Fatal, c"(platform_.get()) != nullptr");
        crate::include::v8_initialization::V8::Dispose();
        crate::include::v8_initialization::V8::DisposePlatform();
        __Cr_unique_ptr_Platform_41566::dtor(&raw mut (*this).platform_);
        WithEmptySharedHeapFlagsMixin_Test::dtor(this as *mut WithEmptySharedHeapFlagsMixin_Test);
    }
}

impl TestWithPlatform {
    #[inline]
    pub unsafe fn platform(this: *const Self) -> *mut Platform { (*this).platform_.get() }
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
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).shared_strings, true);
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
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).harmony_shadow_realm, true);
    }
}

pub type CountersMode = u32;
pub const kNoCounters: CountersMode = 0;
pub const kEnableCounters: CountersMode = 1;

// RAII-like Isolate instance wrapper.
//
// It is the caller's responsibility to ensure that the shared Isolate outlives
// all client Isolates.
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
        __Cr_unique_ptr_CppHeap_ec652::op_assign(IsolateWrapper_cpp_heap_.p(), &raw mut cpp_heap);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateWithContextWrapper {
    pub isolate_wrapper_: IsolateWrapper,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
    pub context_: Local_Context,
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
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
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

//
// A set of mixins from which the test fixtures will be constructed.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestWithPlatform_1 {
    pub base: TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestWithPlatform_1_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1),
    pub delete: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1),
    pub Setup: unsafe fn(*mut WithIsolateMixin_TestWithPlatform_1) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_TestWithPlatform_1_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_TestWithPlatform_1_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestWithPlatform_1_vtable {
        destroy: WithIsolateMixin_TestWithPlatform_1::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_TestWithPlatform_1::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_1_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestWithPlatform {
    pub base: TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_TestWithPlatform),
    pub delete: unsafe fn(*mut WithIsolateMixin_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithIsolateMixin_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_TestWithPlatform_VTABLE: rt::Const<
    (rt::VTable<WithIsolateMixin_TestWithPlatform_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestWithPlatform_vtable {
        destroy: WithIsolateMixin_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_TestWithPlatform::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_8a43 {
    pub base: WithDefaultPlatformMixin_TestWithParam_CompileType,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_8a43_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_8a43),
    pub delete: unsafe fn(*mut WithIsolateMixin_8a43),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_8a43),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_8a43),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_8a43),
    pub Setup: unsafe fn(*mut WithIsolateMixin_8a43) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_8a43_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_8a43_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_8a43_vtable {
            destroy: WithIsolateMixin_8a43::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_8a43::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe { WithIsolateMixin_8a43::dtor((p0 as *mut u8).sub(16) as *mut WithIsolateMixin_8a43) },
            delete: |p0| unsafe {
                WithIsolateMixin_8a43::dtor((p0 as *mut u8).sub(16) as *mut WithIsolateMixin_8a43);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithIsolateMixin_8a43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_8a43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateMixin_8a43_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin_TestWithParam_CompileType::dtor(
            this as *mut WithDefaultPlatformMixin_TestWithParam_CompileType,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_34c0 {
    pub base: WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_34c0_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_34c0),
    pub delete: unsafe fn(*mut WithIsolateMixin_34c0),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_34c0),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_34c0),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_34c0),
    pub Setup: unsafe fn(*mut WithIsolateMixin_34c0) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_34c0_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_34c0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_34c0_vtable {
            destroy: WithIsolateMixin_34c0::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_34c0::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_34c0_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test::dtor(
            this as *mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestJSSharedMemoryWithPlatform {
    pub base: TestJSSharedMemoryWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform),
    pub delete: unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform),
    pub Setup:
        unsafe fn(*mut WithIsolateMixin_TestJSSharedMemoryWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_TestJSSharedMemoryWithPlatform_vtable {
        destroy: WithIsolateMixin_TestJSSharedMemoryWithPlatform::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        TestJSSharedMemoryWithPlatform::dtor(this as *mut TestJSSharedMemoryWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_dc3d {
    pub base: WithDefaultPlatformMixin_4816,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_dc3d_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_dc3d),
    pub delete: unsafe fn(*mut WithIsolateMixin_dc3d),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_dc3d),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_dc3d),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_dc3d),
    pub Setup: unsafe fn(*mut WithIsolateMixin_dc3d) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_dc3d_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_dc3d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_dc3d_vtable {
            destroy: WithIsolateMixin_dc3d::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_dc3d::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_dc3d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithDefaultPlatformMixin_4816::dtor(this as *mut WithDefaultPlatformMixin_4816);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_SharedHeapEmptyTestPlatform {
    pub base: SharedHeapEmptyTestPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform),
    pub delete: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform),
    pub Setup: unsafe fn(*mut WithIsolateMixin_SharedHeapEmptyTestPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_SharedHeapEmptyTestPlatform_vtable {
        destroy: WithIsolateMixin_SharedHeapEmptyTestPlatform::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_SharedHeapEmptyTestPlatform::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        SharedHeapEmptyTestPlatform::dtor(this as *mut SharedHeapEmptyTestPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_0c93 {
    pub base: WithSingleThreadedDefaultPlatformMixin_Test,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_0c93_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_0c93),
    pub delete: unsafe fn(*mut WithIsolateMixin_0c93),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_0c93),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_0c93),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_0c93),
    pub Setup: unsafe fn(*mut WithIsolateMixin_0c93) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_0c93_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_0c93_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_0c93_vtable {
            destroy: WithIsolateMixin_0c93::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_0c93::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_0c93 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithIsolateMixin_0c93_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithSingleThreadedDefaultPlatformMixin_Test::dtor(this as *mut WithSingleThreadedDefaultPlatformMixin_Test);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_b231 {
    pub base: WithCppHeapWithCustomSpace_TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_b231_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_b231),
    pub delete: unsafe fn(*mut WithIsolateMixin_b231),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_b231),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_b231),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_b231),
    pub Setup: unsafe fn(*mut WithIsolateMixin_b231) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_b231_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_b231_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_b231_vtable {
            destroy: WithIsolateMixin_b231::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_b231::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_b231 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_b231_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeapWithCustomSpace_TestWithPlatform::dtor(this as *mut WithCppHeapWithCustomSpace_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_f343 {
    pub base: WithMockPlatformMixin_TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_f343_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_f343),
    pub delete: unsafe fn(*mut WithIsolateMixin_f343),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_f343),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_f343),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_f343),
    pub Setup: unsafe fn(*mut WithIsolateMixin_f343) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_f343_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_f343_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_f343_vtable {
            destroy: WithIsolateMixin_f343::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_f343::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_f343 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f343_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithMockPlatformMixin_TestWithPlatform::dtor(this as *mut WithMockPlatformMixin_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_WithCppHeap_TestWithPlatform {
    pub base: WithCppHeap_TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform),
    pub delete: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithIsolateMixin_WithCppHeap_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_WithCppHeap_TestWithPlatform_vtable {
        destroy: WithIsolateMixin_WithCppHeap_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_WithCppHeap_TestWithPlatform::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap_TestWithPlatform::dtor(this as *mut WithCppHeap_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_42f9 {
    pub base: WithCppHeap_c5ff,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_42f9_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_42f9),
    pub delete: unsafe fn(*mut WithIsolateMixin_42f9),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_42f9),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_42f9),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_42f9),
    pub Setup: unsafe fn(*mut WithIsolateMixin_42f9) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_42f9_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_42f9_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_42f9_vtable {
            destroy: WithIsolateMixin_42f9::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_42f9::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_42f9_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap_c5ff::dtor(this as *mut WithCppHeap_c5ff);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_d51d {
    pub base: WithCppHeap_bc90,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_d51d_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_d51d),
    pub delete: unsafe fn(*mut WithIsolateMixin_d51d),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_d51d),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_d51d),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_d51d),
    pub Setup: unsafe fn(*mut WithIsolateMixin_d51d) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_d51d_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_d51d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_d51d_vtable {
            destroy: WithIsolateMixin_d51d::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_d51d::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_d51d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap_bc90::dtor(this as *mut WithCppHeap_bc90);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_9c72 {
    pub base: WithCppHeap_7f58,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_9c72_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_9c72),
    pub delete: unsafe fn(*mut WithIsolateMixin_9c72),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_9c72),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_9c72),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_9c72),
    pub Setup: unsafe fn(*mut WithIsolateMixin_9c72) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_9c72_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_9c72_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_9c72_vtable {
            destroy: WithIsolateMixin_9c72::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_9c72::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_9c72_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeap_7f58::dtor(this as *mut WithCppHeap_7f58);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_2910 {
    pub base: WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_2910_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_2910),
    pub delete: unsafe fn(*mut WithIsolateMixin_2910),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_2910),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_2910),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_2910),
    pub Setup: unsafe fn(*mut WithIsolateMixin_2910) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_2910_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_2910_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_2910_vtable {
            destroy: WithIsolateMixin_2910::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_2910::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_2910 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_2910_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::dtor(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_3287 {
    pub base: crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_3287_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_3287),
    pub delete: unsafe fn(*mut WithIsolateMixin_3287),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_3287),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_3287),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_3287),
    pub Setup: unsafe fn(*mut WithIsolateMixin_3287) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_3287_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_3287_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_3287_vtable {
            destroy: WithIsolateMixin_3287::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_3287::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateMixin_3287 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_3287_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform::dtor(this as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_e1f4 {
    pub base: WithMockPlatformMixin_WasmUninitializedTestBase,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_f8f6 {
    pub base:
        crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_e1f4_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_e1f4),
    pub delete: unsafe fn(*mut WithIsolateMixin_e1f4),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_e1f4),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_e1f4),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_e1f4),
    pub Setup: unsafe fn(*mut WithIsolateMixin_e1f4) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_f8f6_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_f8f6),
    pub delete: unsafe fn(*mut WithIsolateMixin_f8f6),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_f8f6),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_f8f6),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_f8f6),
    pub Setup: unsafe fn(*mut WithIsolateMixin_f8f6) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_f8f6_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_f8f6_vtable>,)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_f8f6_vtable {
            destroy: WithIsolateMixin_f8f6::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_f8f6::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe {
                crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(p0 as *mut crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
));

pub static WithIsolateMixin_e1f4_VTABLE: rt::Const<(rt::VTable<WithIsolateMixin_e1f4_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateMixin_e1f4_vtable {
            destroy: WithIsolateMixin_e1f4::dtor,
            delete: |p0| unsafe {
                WithIsolateMixin_e1f4::dtor(p0);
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

impl WithIsolateMixin_e1f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_e1f4_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WithMockPlatformMixin_WasmUninitializedTestBase::dtor(
            this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
        );
    }
}

impl WithIsolateMixin_f8f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f8f6_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::dtor(this as *mut crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_WasmUninitializedTestBase {
    pub base: WasmUninitializedTestBase,
    pub isolate_wrapper_: IsolateWrapper,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateMixin_WasmUninitializedTestBase_vtable {
    pub destroy: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase),
    pub delete: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase),
    pub SetUp: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase),
    pub TearDown: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase),
    pub TestBody: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase),
    pub Setup: unsafe fn(*mut WithIsolateMixin_WasmUninitializedTestBase) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateMixin_WasmUninitializedTestBase_VTABLE: rt::Const<(
    rt::VTable<WithIsolateMixin_WasmUninitializedTestBase_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithIsolateMixin_WasmUninitializedTestBase_vtable {
        destroy: WithIsolateMixin_WasmUninitializedTestBase::dtor,
        delete: |p0| unsafe {
            WithIsolateMixin_WasmUninitializedTestBase::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::dtor(&raw mut (*this).isolate_wrapper_);
        WasmUninitializedTestBase::dtor(this as *mut WasmUninitializedTestBase);
    }
}

impl WithIsolateMixin_TestWithPlatform_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_1_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 1, true);
    }
}

impl WithIsolateMixin_TestWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WithIsolateMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_8a43 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_TestWithParam_CompileType::ctor(
            this as *mut WithDefaultPlatformMixin_TestWithParam_CompileType,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_8a43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateMixin_8a43_VTABLE.0.1.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_34c0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test::ctor(
            this as *mut WithDefaultPlatformMixin_WithModuleFeatureFlagsMixin_Test,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_34c0_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithPlatform::ctor(this as *mut TestJSSharedMemoryWithPlatform);
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_TestJSSharedMemoryWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_dc3d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_4816::ctor(this as *mut WithDefaultPlatformMixin_4816);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_dc3d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SharedHeapEmptyTestPlatform::ctor(this as *mut SharedHeapEmptyTestPlatform);
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_SharedHeapEmptyTestPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_0c93 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithSingleThreadedDefaultPlatformMixin_Test::ctor(this as *mut WithSingleThreadedDefaultPlatformMixin_Test);
        (*this).base.base.vptr = &raw const WithIsolateMixin_0c93_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_b231 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeapWithCustomSpace_TestWithPlatform::ctor(this as *mut WithCppHeapWithCustomSpace_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_b231_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_f343 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithMockPlatformMixin_TestWithPlatform::ctor(this as *mut WithMockPlatformMixin_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f343_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_WithCppHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeap_TestWithPlatform::ctor(this as *mut WithCppHeap_TestWithPlatform);
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_42f9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeap_c5ff::ctor(this as *mut WithCppHeap_c5ff);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_42f9_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_d51d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeap_bc90::ctor(this as *mut WithCppHeap_bc90);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_d51d_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_9c72 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeap_7f58::ctor(this as *mut WithCppHeap_7f58);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_9c72_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_2910 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform::ctor(
            this as *mut WithCppHeapWithAllocationBeforeConfigureHeap_TestWithPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_2910_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_3287 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform::ctor(this as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_3287_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_e1f4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithMockPlatformMixin_WasmUninitializedTestBase::ctor(
            this as *mut WithMockPlatformMixin_WasmUninitializedTestBase,
        );
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_e1f4_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_f8f6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::ctor(this as *mut crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = &raw const WithIsolateMixin_f8f6_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmUninitializedTestBase::ctor(this as *mut WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) =
            &raw const WithIsolateMixin_WasmUninitializedTestBase_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::ctor(&raw mut (*this).isolate_wrapper_, 0, true);
    }
}

impl WithIsolateMixin_TestWithPlatform_1 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_TestWithPlatform {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_8a43 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_34c0 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_TestJSSharedMemoryWithPlatform {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_dc3d {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_SharedHeapEmptyTestPlatform {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_0c93 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_b231 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_f343 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_WithCppHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_42f9 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_d51d {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_9c72 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_2910 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_3287 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_e1f4 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_f8f6 {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

impl WithIsolateMixin_WasmUninitializedTestBase {
    #[inline]
    pub unsafe fn v8_isolate(this: *const Self) -> *mut Isolate {
        IsolateWrapper::isolate(&raw const (*this).isolate_wrapper_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_116a {
    pub base: WithIsolateMixin_TestWithPlatform_1,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_116a_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_116a),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_116a),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_116a),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_116a),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_116a),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_116a) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_116a_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_116a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_116a_vtable {
            destroy: WithIsolateScopeMixin_116a::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_116a::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_116a_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestWithPlatform_1::dtor(this as *mut WithIsolateMixin_TestWithPlatform_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_TestWithIsolate {
    pub base: WithIsolateMixin_TestWithPlatform,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct v8_TestWithIsolate_vtable {
    pub destroy: unsafe fn(*mut v8_TestWithIsolate),
    pub delete: unsafe fn(*mut v8_TestWithIsolate),
    pub SetUp: unsafe fn(*mut v8_TestWithIsolate),
    pub TearDown: unsafe fn(*mut v8_TestWithIsolate),
    pub TestBody: unsafe fn(*mut v8_TestWithIsolate),
    pub Setup: unsafe fn(*mut v8_TestWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static v8_TestWithIsolate_VTABLE: rt::Const<(rt::VTable<v8_TestWithIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: v8_TestWithIsolate_vtable {
            destroy: v8_TestWithIsolate::dtor,
            delete: |p0| unsafe {
                v8_TestWithIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const v8_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestWithPlatform::dtor(this as *mut WithIsolateMixin_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_b68d {
    pub base: WithIsolateMixin_8a43,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_b68d_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_b68d),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_b68d),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_b68d),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_b68d),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_b68d),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_b68d) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_b68d_VTABLE: rt::Const<(
    rt::VTable<WithIsolateScopeMixin_b68d_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_b68d_vtable {
            destroy: WithIsolateScopeMixin_b68d::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_b68d::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WithIsolateScopeMixin_b68d::dtor((p0 as *mut u8).sub(16) as *mut WithIsolateScopeMixin_b68d)
            },
            delete: |p0| unsafe {
                WithIsolateScopeMixin_b68d::dtor((p0 as *mut u8).sub(16) as *mut WithIsolateScopeMixin_b68d);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithIsolateScopeMixin_b68d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_b68d_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateScopeMixin_b68d_VTABLE.0.1.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_8a43::dtor(this as *mut WithIsolateMixin_8a43);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_7a61 {
    pub base: WithIsolateMixin_34c0,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_7a61_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_7a61),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_7a61),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_7a61),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_7a61),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_7a61),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_7a61) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_7a61_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_7a61_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_7a61_vtable {
            destroy: WithIsolateScopeMixin_7a61::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_7a61::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7a61_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_34c0::dtor(this as *mut WithIsolateMixin_34c0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_d3d0 {
    pub base: WithIsolateMixin_TestJSSharedMemoryWithPlatform,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_d3d0_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_d3d0),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_d3d0),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_d3d0),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_d3d0),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_d3d0),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_d3d0) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_d3d0_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_d3d0_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_d3d0_vtable {
            destroy: WithIsolateScopeMixin_d3d0::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_d3d0::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_d3d0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_d3d0_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_TestJSSharedMemoryWithPlatform::dtor(
            this as *mut WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_fde5 {
    pub base: WithIsolateMixin_dc3d,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_fde5_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_fde5),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_fde5),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_fde5),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_fde5),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_fde5),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_fde5) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_fde5_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_fde5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_fde5_vtable {
            destroy: WithIsolateScopeMixin_fde5::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_fde5::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fde5_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_dc3d::dtor(this as *mut WithIsolateMixin_dc3d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_3d84 {
    pub base: WithIsolateMixin_SharedHeapEmptyTestPlatform,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_3d84_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_3d84),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_3d84),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_3d84),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_3d84),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_3d84),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_3d84) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_3d84_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_3d84_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_3d84_vtable {
            destroy: WithIsolateScopeMixin_3d84::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_3d84::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_3d84 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_3d84_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_SharedHeapEmptyTestPlatform::dtor(this as *mut WithIsolateMixin_SharedHeapEmptyTestPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_af6f {
    pub base: WithIsolateMixin_0c93,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_af6f_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_af6f),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_af6f),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_af6f),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_af6f),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_af6f),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_af6f) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_af6f_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_af6f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_af6f_vtable {
            destroy: WithIsolateScopeMixin_af6f::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_af6f::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_af6f_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_0c93::dtor(this as *mut WithIsolateMixin_0c93);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_fc78 {
    pub base: WithIsolateMixin_b231,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_fc78_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_fc78),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_fc78),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_fc78),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_fc78),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_fc78),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_fc78) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_fc78_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_fc78_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_fc78_vtable {
            destroy: WithIsolateScopeMixin_fc78::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_fc78::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fc78_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_b231::dtor(this as *mut WithIsolateMixin_b231);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_daf8 {
    pub base: WithIsolateMixin_f343,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_daf8_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_daf8),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_daf8),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_daf8),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_daf8),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_daf8),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_daf8) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_daf8_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_daf8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_daf8_vtable {
            destroy: WithIsolateScopeMixin_daf8::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_daf8::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_daf8_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_f343::dtor(this as *mut WithIsolateMixin_f343);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_0583 {
    pub base: WithIsolateMixin_WithCppHeap_TestWithPlatform,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_0583_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_0583),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_0583),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_0583),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_0583),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_0583),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_0583) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_0583_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_0583_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_0583_vtable {
            destroy: WithIsolateScopeMixin_0583::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_0583::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_0583_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_WithCppHeap_TestWithPlatform::dtor(this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_e382 {
    pub base: WithIsolateMixin_42f9,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_e382_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_e382),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_e382),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_e382),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_e382),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_e382),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_e382) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_e382_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_e382_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_e382_vtable {
            destroy: WithIsolateScopeMixin_e382::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_e382::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_e382 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_e382_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_42f9::dtor(this as *mut WithIsolateMixin_42f9);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_f9b2 {
    pub base: WithIsolateMixin_d51d,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_f9b2_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_f9b2),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_f9b2),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_f9b2),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_f9b2),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_f9b2),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_f9b2) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_f9b2_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_f9b2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_f9b2_vtable {
            destroy: WithIsolateScopeMixin_f9b2::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_f9b2::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_f9b2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_f9b2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_d51d::dtor(this as *mut WithIsolateMixin_d51d);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_7b75 {
    pub base: WithIsolateMixin_9c72,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_7b75_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_7b75),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_7b75),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_7b75),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_7b75),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_7b75),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_7b75) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_7b75_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_7b75_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_7b75_vtable {
            destroy: WithIsolateScopeMixin_7b75::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_7b75::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_7b75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7b75_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_9c72::dtor(this as *mut WithIsolateMixin_9c72);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2fbc {
    pub base: WithIsolateMixin_2910,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2fbc_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_2fbc),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_2fbc),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_2fbc),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_2fbc),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_2fbc),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_2fbc) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_2fbc_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2fbc_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2fbc_vtable {
            destroy: WithIsolateScopeMixin_2fbc::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2fbc::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2fbc_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_2910::dtor(this as *mut WithIsolateMixin_2910);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2df2 {
    pub base: WithIsolateMixin_3287,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2df2_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_2df2),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_2df2),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_2df2),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_2df2),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_2df2),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_2df2) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_2df2_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2df2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2df2_vtable {
            destroy: WithIsolateScopeMixin_2df2::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2df2::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2df2_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_3287::dtor(this as *mut WithIsolateMixin_3287);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_1900 {
    pub base: WithIsolateMixin_e1f4,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2776 {
    pub base: WithIsolateMixin_f8f6,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_2776_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_2776),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_2776),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_2776),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_2776),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_2776),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_2776) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_1900_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_1900),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_1900),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_1900),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_1900),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_1900),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_1900) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_1900_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_1900_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_1900_vtable {
            destroy: WithIsolateScopeMixin_1900::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_1900::dtor(p0);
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

pub static WithIsolateScopeMixin_2776_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_2776_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_2776_vtable {
            destroy: WithIsolateScopeMixin_2776::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_2776::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe {
                crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase::TearDown(p0 as *mut crate::test_::unittests::wasm::streaming_compilation_unittest::WithMockPlatformMixin_WasmUninitializedTestBase)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_2776 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2776_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_f8f6::dtor(this as *mut WithIsolateMixin_f8f6);
    }
}

impl WithIsolateScopeMixin_1900 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_1900_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_e1f4::dtor(this as *mut WithIsolateMixin_e1f4);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_4a4c {
    pub base: WithIsolateMixin_WasmUninitializedTestBase,
    pub isolate_scope_: Isolate_Scope,
    pub handle_scope_: HandleScope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithIsolateScopeMixin_4a4c_vtable {
    pub destroy: unsafe fn(*mut WithIsolateScopeMixin_4a4c),
    pub delete: unsafe fn(*mut WithIsolateScopeMixin_4a4c),
    pub SetUp: unsafe fn(*mut WithIsolateScopeMixin_4a4c),
    pub TearDown: unsafe fn(*mut WithIsolateScopeMixin_4a4c),
    pub TestBody: unsafe fn(*mut WithIsolateScopeMixin_4a4c),
    pub Setup: unsafe fn(*mut WithIsolateScopeMixin_4a4c) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithIsolateScopeMixin_4a4c_VTABLE: rt::Const<(rt::VTable<WithIsolateScopeMixin_4a4c_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithIsolateScopeMixin_4a4c_vtable {
            destroy: WithIsolateScopeMixin_4a4c::dtor,
            delete: |p0| unsafe {
                WithIsolateScopeMixin_4a4c::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithIsolateScopeMixin_4a4c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_4a4c_VTABLE.0.0.slots as *const rt::Table;
        HandleScope::dtor(&raw mut (*this).handle_scope_);
        Isolate_Scope::dtor(&raw mut (*this).isolate_scope_);
        WithIsolateMixin_WasmUninitializedTestBase::dtor(this as *mut WithIsolateMixin_WasmUninitializedTestBase);
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_TestWithPlatform_1::ctor(this as *mut WithIsolateMixin_TestWithPlatform_1);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_116a_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_TestWithPlatform_1::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform_1,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_TestWithPlatform_1::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform_1,
        ));
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_TestWithPlatform::ctor(this as *mut WithIsolateMixin_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const v8_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestWithPlatform,
        ));
    }
}

impl WithIsolateScopeMixin_b68d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_8a43::ctor(this as *mut WithIsolateMixin_8a43);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_b68d_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithIsolateScopeMixin_b68d_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43));
    }
}

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_34c0::ctor(this as *mut WithIsolateMixin_34c0);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7a61_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0));
    }
}

impl WithIsolateScopeMixin_d3d0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_TestJSSharedMemoryWithPlatform::ctor(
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

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_dc3d::ctor(this as *mut WithIsolateMixin_dc3d);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fde5_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d));
    }
}

impl WithIsolateScopeMixin_3d84 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_SharedHeapEmptyTestPlatform::ctor(this as *mut WithIsolateMixin_SharedHeapEmptyTestPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_3d84_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixin_SharedHeapEmptyTestPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixin_SharedHeapEmptyTestPlatform,
        ));
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_0c93::ctor(this as *mut WithIsolateMixin_0c93);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_af6f_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93));
    }
}

impl WithIsolateScopeMixin_fc78 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_b231::ctor(this as *mut WithIsolateMixin_b231);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_fc78_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231));
    }
}

impl WithIsolateScopeMixin_daf8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_f343::ctor(this as *mut WithIsolateMixin_f343);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_daf8_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_f343::v8_isolate(this as *const WithIsolateMixin_f343));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_f343::v8_isolate(this as *const WithIsolateMixin_f343));
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_WithCppHeap_TestWithPlatform::ctor(this as *mut WithIsolateMixin_WithCppHeap_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_0583_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
    }
}

impl WithIsolateScopeMixin_e382 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_42f9::ctor(this as *mut WithIsolateMixin_42f9);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_e382_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_42f9::v8_isolate(this as *const WithIsolateMixin_42f9));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_42f9::v8_isolate(this as *const WithIsolateMixin_42f9));
    }
}

impl WithIsolateScopeMixin_f9b2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_d51d::ctor(this as *mut WithIsolateMixin_d51d);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_f9b2_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d));
    }
}

impl WithIsolateScopeMixin_7b75 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_9c72::ctor(this as *mut WithIsolateMixin_9c72);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_7b75_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72));
    }
}

impl WithIsolateScopeMixin_2fbc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_2910::ctor(this as *mut WithIsolateMixin_2910);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2fbc_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910));
    }
}

impl WithIsolateScopeMixin_2df2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_3287::ctor(this as *mut WithIsolateMixin_3287);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2df2_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287));
    }
}

impl WithIsolateScopeMixin_2776 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_f8f6::ctor(this as *mut WithIsolateMixin_f8f6);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_2776_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_f8f6::v8_isolate(this as *const WithIsolateMixin_f8f6));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_f8f6::v8_isolate(this as *const WithIsolateMixin_f8f6));
    }
}

impl WithIsolateScopeMixin_1900 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_e1f4::ctor(this as *mut WithIsolateMixin_e1f4);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_1900_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ =
            Isolate_Scope::new(WithIsolateMixin_e1f4::v8_isolate(this as *const WithIsolateMixin_e1f4));
        (*this).handle_scope_ =
            HandleScope::new(WithIsolateMixin_e1f4::v8_isolate(this as *const WithIsolateMixin_e1f4));
    }
}

impl WithIsolateScopeMixin_4a4c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateMixin_WasmUninitializedTestBase::ctor(this as *mut WithIsolateMixin_WasmUninitializedTestBase);
        *(this as *mut *const rt::Table) = &raw const WithIsolateScopeMixin_4a4c_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_scope_ = Isolate_Scope::new(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        ));
        (*this).handle_scope_ = HandleScope::new(WithIsolateMixin_WasmUninitializedTestBase::v8_isolate(
            this as *const WithIsolateMixin_WasmUninitializedTestBase,
        ));
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform)
    }
}

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0)
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d)
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93)
    }
}

impl WithIsolateScopeMixin_1900 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate {
        WithIsolateMixin_e1f4::v8_isolate(this as *const WithIsolateMixin_e1f4)
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_b68d {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_34c0::v8_isolate(this as *const WithIsolateMixin_34c0)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_d3d0 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
        ) as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_3d84 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_SharedHeapEmptyTestPlatform::v8_isolate(
            this as *const WithIsolateMixin_SharedHeapEmptyTestPlatform,
        ) as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_fc78 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ) as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_e382 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_42f9::v8_isolate(this as *const WithIsolateMixin_42f9)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_f9b2 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_7b75 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_2fbc {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_2df2 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl WithIsolateScopeMixin_1900 {
    #[inline]
    pub unsafe fn i_isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateMixin_e1f4::v8_isolate(this as *const WithIsolateMixin_e1f4)
            as *mut crate::src::execution::isolate::Isolate
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn MakeName_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        str_: *const i8,
        suffix: i32,
    ) -> DirectHandle_String_ {
        rt::large!(buffer, array_i8_128);
        SNPrintF(span_i8::new_i8_128(buffer), c"%s%d".as_ptr(), rt::va!(str_, suffix));
        DirectHandle_String_::new_String_(Self::MakeString_Isolate_ptr(isolate, array_i8_128::data(buffer)))
    }

    #[inline]
    pub unsafe fn MakeName(this: *mut Self, str_: *const i8, suffix: i32) -> DirectHandle_String_ {
        Self::MakeName_Isolate_ptr(Self::i_isolate(this), str_, suffix)
    }

    #[inline]
    pub unsafe fn MakeString_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        str_: *const i8,
    ) -> Handle_String_ {
        let factory = crate::src::execution::isolate::Isolate::factory(isolate);
        Factory::InternalizeUtf8String(factory, string_view::__Cr_new_i8_ptr_1bb49(str_))
    }

    #[inline]
    pub unsafe fn MakeString(this: *mut Self, str_: *const i8) -> Handle_String_ {
        Self::MakeString_Isolate_ptr(Self::i_isolate(this), str_)
    }

    #[inline]
    pub unsafe fn GetGlobal_JSFunction_Isolate_ptr(
        isolate: *mut crate::src::execution::isolate::Isolate,
        name: *const i8,
    ) -> DirectHandle_JSFunction {
        let str_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            crate::src::execution::isolate::Isolate::factory(isolate),
            string_view::__Cr_new_i8_ptr_1bb49(name),
        ));
        let value = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSGlobalObject(crate::src::execution::isolate::Isolate::global_object(isolate)),
                DirectHandle_Name::new_String__DirectHandle_String_(str_name),
            )
            .ToHandleChecked(),
        );
        Cast_JSFunction_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetGlobal_JSFunction(this: *mut Self, name: *const i8) -> DirectHandle_JSFunction {
        Self::GetGlobal_JSFunction_Isolate_ptr(Self::i_isolate(this), name)
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn RunJS(this: *mut Self, source: *const i8) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn RunJS_Local_Context_i8_ptr(
        this: *mut Self,
        context: Local_Context,
        source: *const i8,
    ) -> Local_Value {
        Self::RunJS_Local_Context_Local_String_(
            this,
            context,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn RunJS_Local_Context_i8_ptr(
        this: *mut Self,
        context: Local_Context,
        source: *const i8,
    ) -> Local_Value {
        Self::RunJS_Local_Context_Local_String_(
            this,
            context,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: *const i8) -> MaybeLocal_Value {
        Self::TryRunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: *const i8) -> MaybeLocal_Value {
        Self::TryRunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: *const i8) -> MaybeLocal_Value {
        Self::TryRunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr(isolate: *mut Isolate, source: Local_String_) -> MaybeLocal_Value {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr_Local_String_(isolate: *mut Isolate, source: Local_String_) -> MaybeLocal_Value {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr(isolate: *mut Isolate, source: Local_String_) -> MaybeLocal_Value {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr(isolate: *mut Isolate, source: Local_String_) -> MaybeLocal_Value {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr(isolate: *mut Isolate, source: Local_String_) -> MaybeLocal_Value {
        let context = Isolate::GetCurrentContext(isolate);
        Self::TryRunJS_Local_Context(context, source)
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn TryRunJS_Local_Context(context: Local_Context, source: Local_String_) -> MaybeLocal_Value {
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn TryRunJS_Local_Context(context: Local_Context, source: Local_String_) -> MaybeLocal_Value {
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn TryRunJS_Local_Context(context: Local_Context, source: Local_String_) -> MaybeLocal_Value {
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn TryRunJS_Local_Context(context: Local_Context, source: Local_String_) -> MaybeLocal_Value {
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn TryRunJS_Local_Context(context: Local_Context, source: Local_String_) -> MaybeLocal_Value {
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context)
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn TryRunJS_Isolate_ptr_Local_Context_i8_ptr(
        isolate: *mut Isolate,
        context: Local_Context,
        source: *const i8,
    ) -> MaybeLocal_Value {
        Self::TryRunJS_Local_Context(
            context,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                source,
                new_string_type::kNormal,
                -1,
            )),
        )
    }

    #[inline]
    pub unsafe fn RunJS_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> Local_Value {
        Self::RunJS_Local_String_(
            this,
            MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalOneByte(
                WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
                source,
            )),
        )
    }

    #[inline]
    pub unsafe fn CompileWithOrigin(
        this: *mut Self,
        source: Local_String_,
        origin_url: Local_String_,
        is_shared_cross_origin: bool,
    ) -> v8_Local_Script_c65f6 {
        let isolate = Isolate::GetCurrent();
        let mut origin = rt::room!(ScriptOrigin);
        ScriptOrigin::ctor(
            &raw mut origin,
            Local_Value::new_String_(origin_url),
            0,
            0,
            is_shared_cross_origin,
            -1,
            Local_Value::new(),
            false,
            false,
            false,
            Local_Data::new(),
        );
        let mut script_source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
            source,
            &raw const origin,
            std::ptr::null_mut::<ScriptCompiler_CachedData>(),
            std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
        );
        let _script_source = rt::guard(&raw mut script_source);
        v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut ScriptCompiler::Compile(
            Isolate::GetCurrentContext(isolate),
            &raw mut script_source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ))
    }

    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl WithIsolateScopeMixin_d3d0 {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl WithIsolateScopeMixin_3d84 {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            OLD_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            NEW_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl WithIsolateScopeMixin_7a61 {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            NEW_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        let iso: *mut crate::src::execution::isolate::Isolate =
            if !isolate.is_null() { isolate } else { Self::i_isolate(this) };
        Heap::CollectGarbage(
            crate::src::execution::isolate::Isolate::heap(iso),
            NEW_SPACE,
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            PerformHeapLimitCheck::new(true),
            PerformIneffectiveMarkCompactCheck::new(true),
        );
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn NewString(this: *mut Self, string: *const i8) -> Local_String_ {
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            string,
            new_string_type::kNormal,
            -1,
        ))
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn NewString(this: *mut Self, string: *const i8) -> Local_String_ {
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            string,
            new_string_type::kNormal,
            -1,
        ))
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn NewNumber(this: *mut Self, value: f64) -> Local_Number {
        Number::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            value,
        )
    }

    #[inline]
    pub unsafe fn EmptyMessageQueues(this: *mut Self) {
        while PumpMessageLoop(
            V8::GetCurrentPlatform(),
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            message_loop_behavior::kDoNotWait,
        ) {}
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn EmptyMessageQueues(this: *mut Self) {
        while PumpMessageLoop(
            V8::GetCurrentPlatform(),
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            message_loop_behavior::kDoNotWait,
        ) {}
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn ExpectString(this: *mut Self, code: *const i8, expected: *const i8) {
        let result = Self::RunJS(this, code);
        rt::check!(Value::IsString(Local_Value::op_arrow(&raw const result)), V8_Fatal, c"result->IsString()");
        let mut utf8 = rt::room!(String__Utf8Value);
        String__Utf8Value::ctor(&raw mut utf8, Isolate::GetCurrent(), result);
        let _utf8 = rt::guard(&raw mut utf8);
        let _cmp = CmpEQImpl_i32_i32(0, strcmp(expected, String__Utf8Value::op_deref(&raw mut utf8)));
        rt::check!(_cmp, V8_Fatal, c"0 == strcmp(expected, *utf8)");
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn RunJS_Local_String_(this: *mut Self, source: Local_String_) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS(this, source))
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn RunJS_Local_String_(this: *mut Self, source: Local_String_) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS_Local_String_(this, source))
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn RunJS_Local_String_(this: *mut Self, source: Local_String_) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS_Local_String_(this, source))
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn RunJS_Local_String_(this: *mut Self, source: Local_String_) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS(this, source))
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn RunJS_Local_String_(this: *mut Self, source: Local_String_) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS_Local_String_(this, source))
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn RunJS_Local_Context_Local_String_(
        this: *mut Self,
        context: Local_Context,
        source: Local_String_,
    ) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS_Local_Context(context, source))
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn RunJS_Local_Context_Local_String_(
        this: *mut Self,
        context: Local_Context,
        source: Local_String_,
    ) -> Local_Value {
        MaybeLocal_Value::ToLocalChecked(&mut Self::TryRunJS_Local_Context(context, source))
    }
}

impl WithIsolateScopeMixin_116a {
    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: Local_String_) -> MaybeLocal_Value {
        Self::TryRunJS_Isolate_ptr(
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
            source,
        )
    }
}

impl v8_TestWithIsolate {
    #[inline]
    pub unsafe fn TryRunJS_Local_String_(this: *mut Self, source: Local_String_) -> MaybeLocal_Value {
        Self::TryRunJS_Isolate_ptr_Local_String_(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            source,
        )
    }
}

impl WithIsolateScopeMixin_fde5 {
    #[inline]
    pub unsafe fn TryRunJS_Local_String_(this: *mut Self, source: Local_String_) -> MaybeLocal_Value {
        Self::TryRunJS_Isolate_ptr(WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d), source)
    }
}

impl WithIsolateScopeMixin_af6f {
    #[inline]
    pub unsafe fn TryRunJS(this: *mut Self, source: Local_String_) -> MaybeLocal_Value {
        Self::TryRunJS_Isolate_ptr(WithIsolateMixin_0c93::v8_isolate(this as *const WithIsolateMixin_0c93), source)
    }
}

impl WithIsolateScopeMixin_0583 {
    #[inline]
    pub unsafe fn TryRunJS_Local_String_(this: *mut Self, source: Local_String_) -> MaybeLocal_Value {
        Self::TryRunJS_Isolate_ptr(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            source,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_5d46 {
    pub base: WithIsolateScopeMixin_116a,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_5d46_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_5d46),
    pub delete: unsafe fn(*mut WithContextMixin_5d46),
    pub SetUp: unsafe fn(*mut WithContextMixin_5d46),
    pub TearDown: unsafe fn(*mut WithContextMixin_5d46),
    pub TestBody: unsafe fn(*mut WithContextMixin_5d46),
    pub Setup: unsafe fn(*mut WithContextMixin_5d46) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_5d46_VTABLE: rt::Const<(rt::VTable<WithContextMixin_5d46_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_5d46_vtable {
            destroy: WithContextMixin_5d46::dtor,
            delete: |p0| unsafe {
                WithContextMixin_5d46::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithContext {
    pub base: v8_TestWithIsolate,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithContext_vtable {
    pub destroy: unsafe fn(*mut TestWithContext),
    pub delete: unsafe fn(*mut TestWithContext),
    pub SetUp: unsafe fn(*mut TestWithContext),
    pub TearDown: unsafe fn(*mut TestWithContext),
    pub TestBody: unsafe fn(*mut TestWithContext),
    pub Setup: unsafe fn(*mut TestWithContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithContext_VTABLE: rt::Const<(rt::VTable<TestWithContext_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithContext_vtable {
        destroy: TestWithContext::dtor,
        delete: |p0| unsafe {
            TestWithContext::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_0b43 {
    pub base: WithIsolateScopeMixin_b68d,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_0b43_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_0b43),
    pub delete: unsafe fn(*mut WithContextMixin_0b43),
    pub SetUp: unsafe fn(*mut WithContextMixin_0b43),
    pub TearDown: unsafe fn(*mut WithContextMixin_0b43),
    pub TestBody: unsafe fn(*mut WithContextMixin_0b43),
    pub Setup: unsafe fn(*mut WithContextMixin_0b43) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_0b43_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_0b43_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_0b43_vtable {
            destroy: WithContextMixin_0b43::dtor,
            delete: |p0| unsafe {
                WithContextMixin_0b43::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe { WithContextMixin_0b43::dtor((p0 as *mut u8).sub(16) as *mut WithContextMixin_0b43) },
            delete: |p0| unsafe {
                WithContextMixin_0b43::dtor((p0 as *mut u8).sub(16) as *mut WithContextMixin_0b43);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithContext {
    pub base: WithIsolateScopeMixin_d3d0,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithContext_vtable {
    pub destroy: unsafe fn(*mut TestJSSharedMemoryWithContext),
    pub delete: unsafe fn(*mut TestJSSharedMemoryWithContext),
    pub SetUp: unsafe fn(*mut TestJSSharedMemoryWithContext),
    pub TearDown: unsafe fn(*mut TestJSSharedMemoryWithContext),
    pub TestBody: unsafe fn(*mut TestJSSharedMemoryWithContext),
    pub Setup: unsafe fn(*mut TestJSSharedMemoryWithContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestJSSharedMemoryWithContext_VTABLE: rt::Const<(rt::VTable<TestJSSharedMemoryWithContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestJSSharedMemoryWithContext_vtable {
            destroy: TestJSSharedMemoryWithContext::dtor,
            delete: |p0| unsafe {
                TestJSSharedMemoryWithContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShadowRealmWithContext {
    pub base: WithIsolateScopeMixin_fde5,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestShadowRealmWithContext_vtable {
    pub destroy: unsafe fn(*mut TestShadowRealmWithContext),
    pub delete: unsafe fn(*mut TestShadowRealmWithContext),
    pub SetUp: unsafe fn(*mut TestShadowRealmWithContext),
    pub TearDown: unsafe fn(*mut TestShadowRealmWithContext),
    pub TestBody: unsafe fn(*mut TestShadowRealmWithContext),
    pub Setup: unsafe fn(*mut TestShadowRealmWithContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestShadowRealmWithContext_VTABLE: rt::Const<(rt::VTable<TestShadowRealmWithContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestShadowRealmWithContext_vtable {
            destroy: TestShadowRealmWithContext::dtor,
            delete: |p0| unsafe {
                TestShadowRealmWithContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_45ed {
    pub base: WithFinalizationRegistryMixin_TestWithIsolate,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_45ed_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_45ed),
    pub delete: unsafe fn(*mut WithContextMixin_45ed),
    pub SetUp: unsafe fn(*mut WithContextMixin_45ed),
    pub TearDown: unsafe fn(*mut WithContextMixin_45ed),
    pub TestBody: unsafe fn(*mut WithContextMixin_45ed),
    pub Setup: unsafe fn(*mut WithContextMixin_45ed) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_45ed_VTABLE: rt::Const<(rt::VTable<WithContextMixin_45ed_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_45ed_vtable {
            destroy: WithContextMixin_45ed::dtor,
            delete: |p0| unsafe {
                WithContextMixin_45ed::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_1866 {
    pub base: WithHeapInternals_bd92,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_1866_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_1866),
    pub delete: unsafe fn(*mut WithContextMixin_1866),
    pub SetUp: unsafe fn(*mut WithContextMixin_1866),
    pub TearDown: unsafe fn(*mut WithContextMixin_1866),
    pub TestBody: unsafe fn(*mut WithContextMixin_1866),
    pub Setup: unsafe fn(*mut WithContextMixin_1866) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_1866_VTABLE: rt::Const<(rt::VTable<WithContextMixin_1866_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_1866_vtable {
            destroy: WithContextMixin_1866::dtor,
            delete: |p0| unsafe {
                WithContextMixin_1866::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapInternalsAndContext {
    pub base: TestWithHeapInternals,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapInternalsAndContext_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapInternalsAndContext),
    pub delete: unsafe fn(*mut TestWithHeapInternalsAndContext),
    pub SetUp: unsafe fn(*mut TestWithHeapInternalsAndContext),
    pub TearDown: unsafe fn(*mut TestWithHeapInternalsAndContext),
    pub TestBody: unsafe fn(*mut TestWithHeapInternalsAndContext),
    pub Setup: unsafe fn(*mut TestWithHeapInternalsAndContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapInternalsAndContext_VTABLE: rt::Const<(rt::VTable<TestWithHeapInternalsAndContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithHeapInternalsAndContext_vtable {
            destroy: TestWithHeapInternalsAndContext::dtor,
            delete: |p0| unsafe {
                TestWithHeapInternalsAndContext::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_785a {
    pub base: WithHeapInternals_c6dd,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_785a_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_785a),
    pub delete: unsafe fn(*mut WithContextMixin_785a),
    pub SetUp: unsafe fn(*mut WithContextMixin_785a),
    pub TearDown: unsafe fn(*mut WithContextMixin_785a),
    pub TestBody: unsafe fn(*mut WithContextMixin_785a),
    pub Setup: unsafe fn(*mut WithContextMixin_785a) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_785a_VTABLE: rt::Const<(rt::VTable<WithContextMixin_785a_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_785a_vtable {
            destroy: WithContextMixin_785a::dtor,
            delete: |p0| unsafe {
                WithContextMixin_785a::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_bafd {
    pub base: WithHeapInternals_f0e5,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_bafd_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_bafd),
    pub delete: unsafe fn(*mut WithContextMixin_bafd),
    pub SetUp: unsafe fn(*mut WithContextMixin_bafd),
    pub TearDown: unsafe fn(*mut WithContextMixin_bafd),
    pub TestBody: unsafe fn(*mut WithContextMixin_bafd),
    pub Setup: unsafe fn(*mut WithContextMixin_bafd) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_bafd_VTABLE: rt::Const<(rt::VTable<WithContextMixin_bafd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_bafd_vtable {
            destroy: WithContextMixin_bafd::dtor,
            delete: |p0| unsafe {
                WithContextMixin_bafd::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_5831 {
    pub base: WithHeapInternals_e674,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_5831_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_5831),
    pub delete: unsafe fn(*mut WithContextMixin_5831),
    pub SetUp: unsafe fn(*mut WithContextMixin_5831),
    pub TearDown: unsafe fn(*mut WithContextMixin_5831),
    pub TestBody: unsafe fn(*mut WithContextMixin_5831),
    pub Setup: unsafe fn(*mut WithContextMixin_5831) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_5831_VTABLE: rt::Const<(rt::VTable<WithContextMixin_5831_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_5831_vtable {
            destroy: WithContextMixin_5831::dtor,
            delete: |p0| unsafe {
                WithContextMixin_5831::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_0480 {
    pub base: WithHeapInternals_1c1e,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_0480_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_0480),
    pub delete: unsafe fn(*mut WithContextMixin_0480),
    pub SetUp: unsafe fn(*mut WithContextMixin_0480),
    pub TearDown: unsafe fn(*mut WithContextMixin_0480),
    pub TestBody: unsafe fn(*mut WithContextMixin_0480),
    pub Setup: unsafe fn(*mut WithContextMixin_0480) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_0480_VTABLE: rt::Const<(rt::VTable<WithContextMixin_0480_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithContextMixin_0480_vtable {
            destroy: WithContextMixin_0480::dtor,
            delete: |p0| unsafe {
                WithContextMixin_0480::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_TestWithIsolateAndZone {
    pub base: TestWithIsolateAndZone,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithContextMixin_TestWithIsolateAndZone_vtable {
    pub destroy: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone),
    pub delete: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone),
    pub SetUp: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone),
    pub TearDown: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone),
    pub TestBody: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone),
    pub Setup: unsafe fn(*mut WithContextMixin_TestWithIsolateAndZone) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithContextMixin_TestWithIsolateAndZone_VTABLE: rt::Const<(
    rt::VTable<WithContextMixin_TestWithIsolateAndZone_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithContextMixin_TestWithIsolateAndZone_vtable {
        destroy: WithContextMixin_TestWithIsolateAndZone::dtor,
        delete: |p0| unsafe {
            WithContextMixin_TestWithIsolateAndZone::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithContextMixin_5d46 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_116a::ctor(this as *mut WithIsolateScopeMixin_116a);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5d46_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
            &raw const context,
        );
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const TestWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }
}

impl WithContextMixin_0b43 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_b68d::ctor(this as *mut WithIsolateScopeMixin_b68d);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0b43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithContextMixin_0b43_VTABLE.0.1.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
            &raw const context,
        );
    }
}

impl TestJSSharedMemoryWithContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_d3d0::ctor(this as *mut WithIsolateScopeMixin_d3d0);
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
            &raw const context,
        );
    }
}

impl TestShadowRealmWithContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_fde5::ctor(this as *mut WithIsolateScopeMixin_fde5);
        *(this as *mut *const rt::Table) = &raw const TestShadowRealmWithContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
            &raw const context,
        );
    }
}

impl WithContextMixin_45ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithFinalizationRegistryMixin_TestWithIsolate::ctor(this as *mut WithFinalizationRegistryMixin_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_45ed_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }
}

impl WithContextMixin_1866 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_bd92::ctor(this as *mut WithHeapInternals_bd92);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_1866_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231),
            &raw const context,
        );
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            &raw const context,
        );
    }
}

impl WithContextMixin_785a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_c6dd::ctor(this as *mut WithHeapInternals_c6dd);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_785a_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
            &raw const context,
        );
    }
}

impl WithContextMixin_bafd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_f0e5::ctor(this as *mut WithHeapInternals_f0e5);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_bafd_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
            &raw const context,
        );
    }
}

impl WithContextMixin_5831 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_e674::ctor(this as *mut WithHeapInternals_e674);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5831_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910),
            &raw const context,
        );
    }
}

impl WithContextMixin_0480 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithHeapInternals_1c1e::ctor(this as *mut WithHeapInternals_1c1e);
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0480_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287),
            &raw const context,
        );
    }
}

impl WithContextMixin_TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::ctor(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            &raw const WithContextMixin_TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
        let context = Context::New(
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        Context::Enter(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset_Context(
            &raw mut (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
            &raw const context,
        );
    }
}

impl WithContextMixin_5d46 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5d46_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform_1::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform_1),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin_116a::dtor(this as *mut WithIsolateScopeMixin_116a);
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate);
    }
}

impl WithContextMixin_0b43 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0b43_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithContextMixin_0b43_VTABLE.0.1.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_8a43::v8_isolate(this as *const WithIsolateMixin_8a43),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin_b68d::dtor(this as *mut WithIsolateScopeMixin_b68d);
    }
}

impl TestJSSharedMemoryWithContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestJSSharedMemoryWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_TestJSSharedMemoryWithPlatform,
            ),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin_d3d0::dtor(this as *mut WithIsolateScopeMixin_d3d0);
    }
}

impl TestShadowRealmWithContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestShadowRealmWithContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithIsolateScopeMixin_fde5::dtor(this as *mut WithIsolateScopeMixin_fde5);
    }
}

impl WithContextMixin_45ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_45ed_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithFinalizationRegistryMixin_TestWithIsolate::dtor(this as *mut WithFinalizationRegistryMixin_TestWithIsolate);
    }
}

impl WithContextMixin_1866 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_1866_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_b231::v8_isolate(this as *const WithIsolateMixin_b231),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithHeapInternals_bd92::dtor(this as *mut WithHeapInternals_bd92);
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TestWithHeapInternalsAndContext_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals);
    }
}

impl WithContextMixin_785a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_785a_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_d51d::v8_isolate(this as *const WithIsolateMixin_d51d),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithHeapInternals_c6dd::dtor(this as *mut WithHeapInternals_c6dd);
    }
}

impl WithContextMixin_bafd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_bafd_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_9c72::v8_isolate(this as *const WithIsolateMixin_9c72),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithHeapInternals_f0e5::dtor(this as *mut WithHeapInternals_f0e5);
    }
}

impl WithContextMixin_5831 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_5831_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_2910::v8_isolate(this as *const WithIsolateMixin_2910),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithHeapInternals_e674::dtor(this as *mut WithHeapInternals_e674);
    }
}

impl WithContextMixin_0480 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithContextMixin_0480_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_3287::v8_isolate(this as *const WithIsolateMixin_3287),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        WithHeapInternals_1c1e::dtor(this as *mut WithHeapInternals_1c1e);
    }
}

impl WithContextMixin_TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const WithContextMixin_TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        Context::Exit(Local_Context::op_arrow(&PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
        Global_Context::dtor(&raw mut (*this).context_);
        TestWithIsolateAndZone::dtor(this as *mut TestWithIsolateAndZone);
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local_Context { Self::v8_context(this) }
}

impl WithContextMixin_45ed {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local_Context { Self::v8_context(this) }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local_Context { Self::v8_context(this) }
}

impl WithContextMixin_TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn context(this: *const Self) -> Local_Context { Self::v8_context(this) }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )
    }
}

impl TestShadowRealmWithContext {
    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_dc3d::v8_isolate(this as *const WithIsolateMixin_dc3d),
        )
    }
}

impl WithContextMixin_45ed {
    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
        )
    }
}

impl WithContextMixin_TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn v8_context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform),
        )
    }
}

impl TestWithContext {
    #[inline]
    pub unsafe fn SetGlobalProperty(this: *mut Self, name: *const i8, value: Local_Value) {
        rt::check!(
            Maybe_bool::FromJust(&mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&Self::v8_context(this)))),
                Self::v8_context(this),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, name)),
                value
            )),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

impl WithContextMixin_45ed {
    #[inline]
    pub unsafe fn SetGlobalProperty(this: *mut Self, name: *const i8, value: Local_Value) {
        rt::check!(
            Maybe_bool::FromJust(&mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&Self::v8_context(this)))),
                Self::v8_context(this),
                Local_Value::new_String_(v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, name)),
                value
            )),
            V8_Fatal,
            c"v8_context() ->Global() ->Set(v8_context(), TMixin::NewString(name), value) .FromJust()"
        );
    }
}

impl TestWithHeapInternalsAndContext {
    #[inline]
    pub unsafe fn SetGlobalProperty(this: *mut Self, name: *const i8, value: Local_Value) {
        rt::check!(
            Maybe_bool::FromJust(&mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&Self::v8_context(this)))),
                Self::v8_context(this),
                Local_Value::new_String_(WithIsolateScopeMixin_0583::NewString(
                    this as *mut WithIsolateScopeMixin_0583,
                    name
                )),
                value
            )),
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
    pub GetNativeFunctionTemplate: unsafe fn(*mut PrintExtension, *mut Isolate, usize) -> Local_FunctionTemplate,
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
        name: Local_String_,
    ) -> Local_FunctionTemplate {
        FunctionTemplate::New(
            isolate,
            Some(Self::Print),
            Local_Data::new(),
            Local_Signature::new(),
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
    pub unsafe fn Print(info: *const FunctionCallbackInfo_Value) {
        rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
        let mut i: i32 = 0;
        while i < FunctionCallbackInfo_Value::Length(info) {
            {
                if i != 0 {
                    rt::printf(c" ".as_ptr(), rt::va!());
                }
                let _scope = rt::scoped(HandleScope::new(FunctionCallbackInfo_Value::GetIsolate(info)));
                let mut str_ = rt::room!(String__Utf8Value);
                String__Utf8Value::ctor(
                    &raw mut str_,
                    FunctionCallbackInfo_Value::GetIsolate(info),
                    FunctionCallbackInfo_Value::op_index(info, i),
                );
                let _str = rt::guard(&raw mut str_);
                if String__Utf8Value::op_deref(&raw mut str_).is_null() {
                    return;
                }
                rt::printf(c"%s".as_ptr(), rt::va!(String__Utf8Value::op_deref(&raw mut str_)));
            }
            i = i.wrapping_add(1);
        }
        rt::printf(c"\n".as_ptr(), rt::va!());
    }
}

// Run a ScriptStreamingTask in a separate thread.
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
        rt::large!(thread, Self);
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
pub unsafe fn TryRunJS(isolate: *mut Isolate, context: Local_Context, source: *const i8) -> MaybeLocal_Value {
    v8_TestWithIsolate::TryRunJS_Isolate_ptr_Local_Context_i8_ptr(isolate, context, source)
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
pub struct TestWithNativeContextAndCounters {
    pub base: WithContextMixin_5d46,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextAndCounters_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextAndCounters),
    pub delete: unsafe fn(*mut TestWithNativeContextAndCounters),
    pub SetUp: unsafe fn(*mut TestWithNativeContextAndCounters),
    pub TearDown: unsafe fn(*mut TestWithNativeContextAndCounters),
    pub TestBody: unsafe fn(*mut TestWithNativeContextAndCounters),
    pub Setup: unsafe fn(*mut TestWithNativeContextAndCounters) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContextAndCounters_VTABLE: rt::Const<(rt::VTable<TestWithNativeContextAndCounters_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContextAndCounters_vtable {
            destroy: TestWithNativeContextAndCounters::dtor,
            delete: |p0| unsafe {
                TestWithNativeContextAndCounters::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_5d46::dtor(this as *mut WithContextMixin_5d46); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContext_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContext),
    pub delete: unsafe fn(*mut TestWithNativeContext),
    pub SetUp: unsafe fn(*mut TestWithNativeContext),
    pub TearDown: unsafe fn(*mut TestWithNativeContext),
    pub TestBody: unsafe fn(*mut TestWithNativeContext),
    pub Setup: unsafe fn(*mut TestWithNativeContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContext_VTABLE: rt::Const<(rt::VTable<TestWithNativeContext_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContext_vtable {
            destroy: TestWithNativeContext::dtor,
            delete: |p0| unsafe {
                TestWithNativeContext::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_3017 {
    pub base: WithContextMixin_0b43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_3017_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_3017),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_3017),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_3017),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_3017),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_3017),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_3017) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_3017_VTABLE: rt::Const<(
    rt::VTable<WithInternalIsolateMixin_3017_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_3017_vtable {
            destroy: WithInternalIsolateMixin_3017::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_3017::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe {
                WithInternalIsolateMixin_3017::dtor((p0 as *mut u8).sub(16) as *mut WithInternalIsolateMixin_3017)
            },
            delete: |p0| unsafe {
                WithInternalIsolateMixin_3017::dtor((p0 as *mut u8).sub(16) as *mut WithInternalIsolateMixin_3017);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithInternalIsolateMixin_3017 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_0b43::dtor(this as *mut WithContextMixin_0b43); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithNativeContext {
    pub base: TestJSSharedMemoryWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithNativeContext_vtable {
    pub destroy: unsafe fn(*mut TestJSSharedMemoryWithNativeContext),
    pub delete: unsafe fn(*mut TestJSSharedMemoryWithNativeContext),
    pub SetUp: unsafe fn(*mut TestJSSharedMemoryWithNativeContext),
    pub TearDown: unsafe fn(*mut TestJSSharedMemoryWithNativeContext),
    pub TestBody: unsafe fn(*mut TestJSSharedMemoryWithNativeContext),
    pub Setup: unsafe fn(*mut TestJSSharedMemoryWithNativeContext) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestJSSharedMemoryWithNativeContext_VTABLE: rt::Const<(
    rt::VTable<TestJSSharedMemoryWithNativeContext_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestJSSharedMemoryWithNativeContext_vtable {
        destroy: TestJSSharedMemoryWithNativeContext::dtor,
        delete: |p0| unsafe {
            TestJSSharedMemoryWithNativeContext::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithContext::dtor(this as *mut TestJSSharedMemoryWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_1626 {
    pub base: WithContextMixin_45ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_1626_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_1626),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_1626),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_1626),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_1626),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_1626),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_1626) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_1626_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_1626_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_1626_vtable {
            destroy: WithInternalIsolateMixin_1626::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_1626::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithContextMixin_45ed::dtor(this as *mut WithContextMixin_45ed); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TestWithIsolate {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TestWithIsolate_vtable {
    pub destroy: unsafe fn(*mut internal_TestWithIsolate),
    pub delete: unsafe fn(*mut internal_TestWithIsolate),
    pub SetUp: unsafe fn(*mut internal_TestWithIsolate),
    pub TearDown: unsafe fn(*mut internal_TestWithIsolate),
    pub TestBody: unsafe fn(*mut internal_TestWithIsolate),
    pub Setup: unsafe fn(*mut internal_TestWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static internal_TestWithIsolate_VTABLE: rt::Const<(rt::VTable<internal_TestWithIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: internal_TestWithIsolate_vtable {
            destroy: internal_TestWithIsolate::dtor,
            delete: |p0| unsafe {
                internal_TestWithIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl internal_TestWithIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithIsolate {
    pub base: WithIsolateScopeMixin_d3d0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestJSSharedMemoryWithIsolate_vtable {
    pub destroy: unsafe fn(*mut TestJSSharedMemoryWithIsolate),
    pub delete: unsafe fn(*mut TestJSSharedMemoryWithIsolate),
    pub SetUp: unsafe fn(*mut TestJSSharedMemoryWithIsolate),
    pub TearDown: unsafe fn(*mut TestJSSharedMemoryWithIsolate),
    pub TestBody: unsafe fn(*mut TestJSSharedMemoryWithIsolate),
    pub Setup: unsafe fn(*mut TestJSSharedMemoryWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestJSSharedMemoryWithIsolate_VTABLE: rt::Const<(rt::VTable<TestJSSharedMemoryWithIsolate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestJSSharedMemoryWithIsolate_vtable {
            destroy: TestJSSharedMemoryWithIsolate::dtor,
            delete: |p0| unsafe {
                TestJSSharedMemoryWithIsolate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_d3d0::dtor(this as *mut WithIsolateScopeMixin_d3d0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_38e2 {
    pub base: WithIsolateScopeMixin_3d84,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_38e2_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_38e2),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_38e2),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_38e2),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_38e2),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_38e2),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_38e2) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_38e2_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_38e2_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_38e2_vtable {
            destroy: WithInternalIsolateMixin_38e2::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_38e2::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_38e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_3d84::dtor(this as *mut WithIsolateScopeMixin_3d84); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_9c7e {
    pub base: WithIsolateScopeMixin_fc78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_9c7e_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_9c7e),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_9c7e),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_9c7e),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_9c7e),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_9c7e),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_9c7e) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_9c7e_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_9c7e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_9c7e_vtable {
            destroy: WithInternalIsolateMixin_9c7e::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_9c7e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_9c7e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_fc78::dtor(this as *mut WithIsolateScopeMixin_fc78); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_091f {
    pub base: WithIsolateScopeMixin_0583,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_091f_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_091f),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_091f),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_091f),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_091f),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_091f),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_091f) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_091f_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_091f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_091f_vtable {
            destroy: WithInternalIsolateMixin_091f::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_091f::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_0583::dtor(this as *mut WithIsolateScopeMixin_0583); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_d957 {
    pub base: WithIsolateScopeMixin_e382,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_d957_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_d957),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_d957),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_d957),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_d957),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_d957),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_d957) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_d957_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_d957_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_d957_vtable {
            destroy: WithInternalIsolateMixin_d957::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_d957::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_d957 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_e382::dtor(this as *mut WithIsolateScopeMixin_e382); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_aac1 {
    pub base: WithIsolateScopeMixin_f9b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_aac1_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_aac1),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_aac1),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_aac1),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_aac1),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_aac1),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_aac1) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_aac1_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_aac1_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_aac1_vtable {
            destroy: WithInternalIsolateMixin_aac1::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_aac1::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_aac1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_f9b2::dtor(this as *mut WithIsolateScopeMixin_f9b2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_bc1f {
    pub base: WithIsolateScopeMixin_7b75,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_bc1f_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_bc1f),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_bc1f),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_bc1f),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_bc1f),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_bc1f),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_bc1f) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_bc1f_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_bc1f_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_bc1f_vtable {
            destroy: WithInternalIsolateMixin_bc1f::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_bc1f::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_bc1f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_7b75::dtor(this as *mut WithIsolateScopeMixin_7b75); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_4ce3 {
    pub base: WithIsolateScopeMixin_2fbc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_4ce3_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_4ce3),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_4ce3),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_4ce3),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_4ce3),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_4ce3),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_4ce3) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_4ce3_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_4ce3_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_4ce3_vtable {
            destroy: WithInternalIsolateMixin_4ce3::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_4ce3::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_4ce3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_2fbc::dtor(this as *mut WithIsolateScopeMixin_2fbc); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_b23e {
    pub base: WithIsolateScopeMixin_2df2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithInternalIsolateMixin_b23e_vtable {
    pub destroy: unsafe fn(*mut WithInternalIsolateMixin_b23e),
    pub delete: unsafe fn(*mut WithInternalIsolateMixin_b23e),
    pub SetUp: unsafe fn(*mut WithInternalIsolateMixin_b23e),
    pub TearDown: unsafe fn(*mut WithInternalIsolateMixin_b23e),
    pub TestBody: unsafe fn(*mut WithInternalIsolateMixin_b23e),
    pub Setup: unsafe fn(*mut WithInternalIsolateMixin_b23e) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithInternalIsolateMixin_b23e_VTABLE: rt::Const<(rt::VTable<WithInternalIsolateMixin_b23e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithInternalIsolateMixin_b23e_vtable {
            destroy: WithInternalIsolateMixin_b23e::dtor,
            delete: |p0| unsafe {
                WithInternalIsolateMixin_b23e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithInternalIsolateMixin_b23e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_2df2::dtor(this as *mut WithIsolateScopeMixin_2df2); }
}

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_5d46::ctor(this as *mut WithContextMixin_5d46);
        *(this as *mut *const rt::Table) =
            &raw const TestWithNativeContextAndCounters_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContext_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_3017 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_0b43::ctor(this as *mut WithContextMixin_0b43);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_3017_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithInternalIsolateMixin_3017_VTABLE.0.1.slots as *const rt::Table;
    }
}

impl TestJSSharedMemoryWithNativeContext {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithContext::ctor(this as *mut TestJSSharedMemoryWithContext);
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithNativeContext_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithContextMixin_45ed::ctor(this as *mut WithContextMixin_45ed);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_1626_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl internal_TestWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const internal_TestWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_d3d0::ctor(this as *mut WithIsolateScopeMixin_d3d0);
        *(this as *mut *const rt::Table) =
            &raw const TestJSSharedMemoryWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_38e2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_3d84::ctor(this as *mut WithIsolateScopeMixin_3d84);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_38e2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_9c7e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_fc78::ctor(this as *mut WithIsolateScopeMixin_fc78);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_9c7e_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_0583::ctor(this as *mut WithIsolateScopeMixin_0583);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_091f_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_d957 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_e382::ctor(this as *mut WithIsolateScopeMixin_e382);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_d957_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_aac1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_f9b2::ctor(this as *mut WithIsolateScopeMixin_f9b2);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_aac1_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_bc1f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_7b75::ctor(this as *mut WithIsolateScopeMixin_7b75);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_bc1f_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_4ce3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_2fbc::ctor(this as *mut WithIsolateScopeMixin_2fbc);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_4ce3_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithInternalIsolateMixin_b23e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_2df2::ctor(this as *mut WithIsolateScopeMixin_2df2);
        *(this as *mut *const rt::Table) =
            &raw const WithInternalIsolateMixin_b23e_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory {
        crate::src::execution::isolate::Isolate::factory(Self::isolate(this))
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory {
        crate::src::execution::isolate::Isolate::factory(Self::isolate(this))
    }
}

impl internal_TestWithIsolate {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory {
        crate::src::execution::isolate::Isolate::factory(Self::isolate(this))
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn factory(this: *const Self) -> *mut Factory {
        crate::src::execution::isolate::Isolate::factory(Self::isolate(this))
    }
}

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_116a::i_isolate(this as *const WithIsolateScopeMixin_116a)
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)
    }
}

impl WithInternalIsolateMixin_3017 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_b68d::i_isolate(this as *const WithIsolateScopeMixin_b68d)
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)
    }
}

impl internal_TestWithIsolate {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate)
    }
}

impl WithInternalIsolateMixin_9c7e {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_fc78::i_isolate(this as *const WithIsolateScopeMixin_fc78)
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583)
    }
}

impl WithInternalIsolateMixin_4ce3 {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_2fbc::i_isolate(this as *const WithIsolateScopeMixin_2fbc)
    }
}

impl WithInternalIsolateMixin_b23e {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut crate::src::execution::isolate::Isolate {
        WithIsolateScopeMixin_2df2::i_isolate(this as *const WithIsolateScopeMixin_2df2)
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle_NativeContext {
        DirectHandle_NativeContext::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
            Self::isolate(this),
        ))
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle_NativeContext {
        DirectHandle_NativeContext::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
            Self::isolate(this),
        ))
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn native_context(this: *const Self) -> DirectHandle_NativeContext {
        DirectHandle_NativeContext::new_NativeContext(crate::src::execution::isolate::Isolate::native_context(
            Self::isolate(this),
        ))
    }
}

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn RunJS_Object(this: *mut Self, source: *const i8) -> Handle_Object {
        Cast_Object_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn RunJS_HeapObject(this: *mut Self, source: *const i8) -> Handle_HeapObject {
        Cast_HeapObject_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSFunction(this: *mut Self, source: *const i8) -> Handle_JSFunction {
        Cast_JSFunction_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSObject(this: *mut Self, source: *const i8) -> Handle_JSObject {
        Cast_JSObject_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSRegExp(this: *mut Self, source: *const i8) -> Handle_JSRegExp {
        Cast_JSRegExp_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_Object(this: *mut Self, source: *const i8) -> Handle_Object {
        Cast_Object_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_Smi(this: *mut Self, source: *const i8) -> Handle_Smi {
        Cast_Smi_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_String_(this: *mut Self, source: *const i8) -> Handle_String_ {
        Cast_String__Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn RunJS_JSArray(this: *mut Self, source: *const i8) -> Handle_JSArray {
        Cast_JSArray_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSBoundFunction(this: *mut Self, source: *const i8) -> Handle_JSBoundFunction {
        Cast_JSBoundFunction_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSFunction(this: *mut Self, source: *const i8) -> Handle_JSFunction {
        Cast_JSFunction_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSPromise(this: *mut Self, source: *const i8) -> Handle_JSPromise {
        Cast_JSPromise_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSProxy(this: *mut Self, source: *const i8) -> Handle_JSProxy {
        Cast_JSProxy_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSReceiver(this: *mut Self, source: *const i8) -> Handle_JSReceiver {
        Cast_JSReceiver_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_Object(this: *mut Self, source: *const i8) -> Handle_Object {
        Cast_Object_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn RunJS_HeapObject(this: *mut Self, source: *const i8) -> Handle_HeapObject {
        Cast_HeapObject_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSFunction(this: *mut Self, source: *const i8) -> Handle_JSFunction {
        Cast_JSFunction_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSObject(this: *mut Self, source: *const i8) -> Handle_JSObject {
        Cast_JSObject_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSReceiver(this: *mut Self, source: *const i8) -> Handle_JSReceiver {
        Cast_JSReceiver_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_Object(this: *mut Self, source: *const i8) -> Handle_Object {
        Cast_Object_Object_Handle(Self::RunJSInternal(this, source), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn RunJS_JSArray(this: *mut Self, context: Local_Context, source: *const i8) -> Handle_JSArray {
        Cast_JSArray_Object_Handle(
            Self::RunJSInternal_Local_Context(this, context, source),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn RunJS_Object_Local_Context(
        this: *mut Self,
        context: Local_Context,
        source: *const i8,
    ) -> Handle_Object {
        Cast_Object_Object_Handle(
            Self::RunJSInternal_Local_Context(this, context, source),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl TestWithNativeContextAndCounters {
    #[inline]
    pub unsafe fn RunJSInternal(this: *mut Self, source: *const i8) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&WithIsolateScopeMixin_116a::RunJS(this as *mut WithIsolateScopeMixin_116a, source))
                as *const Data,
            false,
        )
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn RunJSInternal(this: *mut Self, source: *const i8) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, source)) as *const Data,
            false,
        )
    }
}

impl WithInternalIsolateMixin_1626 {
    #[inline]
    pub unsafe fn RunJSInternal(this: *mut Self, source: *const i8) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&v8_TestWithIsolate::RunJS(this as *mut v8_TestWithIsolate, source)) as *const Data,
            false,
        )
    }
}

impl WithInternalIsolateMixin_091f {
    #[inline]
    pub unsafe fn RunJSInternal(this: *mut Self, source: *const i8) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&WithIsolateScopeMixin_0583::RunJS(this as *mut WithIsolateScopeMixin_0583, source))
                as *const Data,
            false,
        )
    }

    #[inline]
    pub unsafe fn RunJSInternal_Local_Context(
        this: *mut Self,
        context: Local_Context,
        source: *const i8,
    ) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&WithIsolateScopeMixin_0583::RunJS_Local_Context_i8_ptr(
                this as *mut WithIsolateScopeMixin_0583,
                context,
                source,
            )) as *const Data,
            false,
        )
    }
}

impl TestWithNativeContext {
    #[inline]
    pub unsafe fn RunJS_JSFunction_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> DirectHandle_JSFunction {
        DirectHandle_JSFunction::new_JSFunction(Cast_JSFunction_Object_Handle(
            Self::RunJSInternal_ExternalOneByteStringResource_ptr(this, source),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn RunJSInternal_ExternalOneByteStringResource_ptr(
        this: *mut Self,
        source: *mut String__ExternalOneByteStringResource,
    ) -> Handle_Object {
        Utils::OpenHandle_Data_ptr(
            Local_Value::op_deref(&v8_TestWithIsolate::RunJS_ExternalOneByteStringResource_ptr(
                this as *mut v8_TestWithIsolate,
                source,
            )) as *const Data,
            false,
        )
    }

    #[inline]
    pub unsafe fn random_number_generator(this: *const Self) -> *mut RandomNumberGenerator {
        crate::src::execution::isolate::Isolate::random_number_generator(Self::isolate(this))
    }
}

impl internal_TestWithIsolate {
    #[inline]
    pub unsafe fn random_number_generator(this: *const Self) -> *mut RandomNumberGenerator {
        crate::src::execution::isolate::Isolate::random_number_generator(Self::isolate(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithContextAndZone {
    pub base: TestWithContext,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithContextAndZone_vtable {
    pub destroy: unsafe fn(*mut TestWithContextAndZone),
    pub delete: unsafe fn(*mut TestWithContextAndZone),
    pub SetUp: unsafe fn(*mut TestWithContextAndZone),
    pub TearDown: unsafe fn(*mut TestWithContextAndZone),
    pub TestBody: unsafe fn(*mut TestWithContextAndZone),
    pub Setup: unsafe fn(*mut TestWithContextAndZone) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithContextAndZone_VTABLE: rt::Const<(rt::VTable<TestWithContextAndZone_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithContextAndZone_vtable {
            destroy: TestWithContextAndZone::dtor,
            delete: |p0| unsafe {
                TestWithContextAndZone::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        TestWithContext::dtor(this as *mut TestWithContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZone {
    pub base: TestWithPlatform,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithZone_vtable {
    pub destroy: unsafe fn(*mut TestWithZone),
    pub delete: unsafe fn(*mut TestWithZone),
    pub SetUp: unsafe fn(*mut TestWithZone),
    pub TearDown: unsafe fn(*mut TestWithZone),
    pub TestBody: unsafe fn(*mut TestWithZone),
    pub Setup: unsafe fn(*mut TestWithZone) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithZone_VTABLE: rt::Const<(rt::VTable<TestWithZone_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithZone_vtable {
        destroy: TestWithZone::dtor,
        delete: |p0| unsafe {
            TestWithZone::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestWithZone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestWithZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_3cb5 {
    pub base: WithDefaultPlatformMixin_356f,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_3cb5_vtable {
    pub destroy: unsafe fn(*mut WithZoneMixin_3cb5),
    pub delete: unsafe fn(*mut WithZoneMixin_3cb5),
    pub SetUp: unsafe fn(*mut WithZoneMixin_3cb5),
    pub TearDown: unsafe fn(*mut WithZoneMixin_3cb5),
    pub TestBody: unsafe fn(*mut WithZoneMixin_3cb5),
    pub Setup: unsafe fn(*mut WithZoneMixin_3cb5) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithZoneMixin_3cb5_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_3cb5_vtable>,
    rt::VTable<WithParamInterface_tuple_ValueType_bool_SharedFlag_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_3cb5_vtable {
            destroy: WithZoneMixin_3cb5::dtor,
            delete: |p0| unsafe {
                WithZoneMixin_3cb5::dtor(p0);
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
        slots: WithParamInterface_tuple_ValueType_bool_SharedFlag_vtable {
            destroy: |p0| unsafe { WithZoneMixin_3cb5::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_3cb5) },
            delete: |p0| unsafe {
                WithZoneMixin_3cb5::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_3cb5);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithZoneMixin_3cb5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_3cb5_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithZoneMixin_3cb5_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin_356f::dtor(this as *mut WithDefaultPlatformMixin_356f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_9a1a {
    pub base: WithDefaultPlatformMixin_cf04,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_9a1a_vtable {
    pub destroy: unsafe fn(*mut WithZoneMixin_9a1a),
    pub delete: unsafe fn(*mut WithZoneMixin_9a1a),
    pub SetUp: unsafe fn(*mut WithZoneMixin_9a1a),
    pub TearDown: unsafe fn(*mut WithZoneMixin_9a1a),
    pub TestBody: unsafe fn(*mut WithZoneMixin_9a1a),
    pub Setup: unsafe fn(*mut WithZoneMixin_9a1a) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithZoneMixin_9a1a_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_9a1a_vtable>,
    rt::VTable<WithParamInterface_tuple_ValueType_SharedFlag_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_9a1a_vtable {
            destroy: WithZoneMixin_9a1a::dtor,
            delete: |p0| unsafe {
                WithZoneMixin_9a1a::dtor(p0);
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
        slots: WithParamInterface_tuple_ValueType_SharedFlag_vtable {
            destroy: |p0| unsafe { WithZoneMixin_9a1a::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_9a1a) },
            delete: |p0| unsafe {
                WithZoneMixin_9a1a::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_9a1a);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithZoneMixin_9a1a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_9a1a_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithZoneMixin_9a1a_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin_cf04::dtor(this as *mut WithDefaultPlatformMixin_cf04);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_fd04 {
    pub base: WithDefaultPlatformMixin_TestWithParam_AddressType,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_fd04_vtable {
    pub destroy: unsafe fn(*mut WithZoneMixin_fd04),
    pub delete: unsafe fn(*mut WithZoneMixin_fd04),
    pub SetUp: unsafe fn(*mut WithZoneMixin_fd04),
    pub TearDown: unsafe fn(*mut WithZoneMixin_fd04),
    pub TestBody: unsafe fn(*mut WithZoneMixin_fd04),
    pub Setup: unsafe fn(*mut WithZoneMixin_fd04) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithZoneMixin_fd04_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_fd04_vtable>,
    rt::VTable<WithParamInterface_AddressType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_fd04_vtable {
            destroy: WithZoneMixin_fd04::dtor,
            delete: |p0| unsafe {
                WithZoneMixin_fd04::dtor(p0);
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
        slots: WithParamInterface_AddressType_vtable {
            destroy: |p0| unsafe { WithZoneMixin_fd04::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_fd04) },
            delete: |p0| unsafe {
                WithZoneMixin_fd04::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_fd04);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithZoneMixin_fd04 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fd04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_AddressType.vptr =
            &raw const WithZoneMixin_fd04_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithDefaultPlatformMixin_TestWithParam_AddressType::dtor(
            this as *mut WithDefaultPlatformMixin_TestWithParam_AddressType,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextAndZone {
    pub base: TestWithNativeContext,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithNativeContextAndZone_vtable {
    pub destroy: unsafe fn(*mut TestWithNativeContextAndZone),
    pub delete: unsafe fn(*mut TestWithNativeContextAndZone),
    pub SetUp: unsafe fn(*mut TestWithNativeContextAndZone),
    pub TearDown: unsafe fn(*mut TestWithNativeContextAndZone),
    pub TestBody: unsafe fn(*mut TestWithNativeContextAndZone),
    pub Setup: unsafe fn(*mut TestWithNativeContextAndZone) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithNativeContextAndZone_VTABLE: rt::Const<(rt::VTable<TestWithNativeContextAndZone_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithNativeContextAndZone_vtable {
            destroy: TestWithNativeContextAndZone::dtor,
            delete: |p0| unsafe {
                TestWithNativeContextAndZone::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithNativeContextAndZone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        TestWithNativeContext::dtor(this as *mut TestWithNativeContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_fcdb {
    pub base: WithInternalIsolateMixin_3017,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithZoneMixin_fcdb_vtable {
    pub destroy: unsafe fn(*mut WithZoneMixin_fcdb),
    pub delete: unsafe fn(*mut WithZoneMixin_fcdb),
    pub SetUp: unsafe fn(*mut WithZoneMixin_fcdb),
    pub TearDown: unsafe fn(*mut WithZoneMixin_fcdb),
    pub TestBody: unsafe fn(*mut WithZoneMixin_fcdb),
    pub Setup: unsafe fn(*mut WithZoneMixin_fcdb) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithZoneMixin_fcdb_VTABLE: rt::Const<(
    rt::VTable<WithZoneMixin_fcdb_vtable>,
    rt::VTable<WithParamInterface_CompileType_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithZoneMixin_fcdb_vtable {
            destroy: WithZoneMixin_fcdb::dtor,
            delete: |p0| unsafe {
                WithZoneMixin_fcdb::dtor(p0);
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
        slots: WithParamInterface_CompileType_vtable {
            destroy: |p0| unsafe { WithZoneMixin_fcdb::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_fcdb) },
            delete: |p0| unsafe {
                WithZoneMixin_fcdb::dtor((p0 as *mut u8).sub(16) as *mut WithZoneMixin_fcdb);
                rt::operator_delete((p0 as *mut u8).sub(16) as *mut rt::c_void);
            },
        },
    },
));

impl WithZoneMixin_fcdb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fcdb_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithZoneMixin_fcdb_VTABLE.0.1.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        WithInternalIsolateMixin_3017::dtor(this as *mut WithInternalIsolateMixin_3017);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolateAndZone {
    pub base: internal_TestWithIsolate,
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithIsolateAndZone_vtable {
    pub destroy: unsafe fn(*mut TestWithIsolateAndZone),
    pub delete: unsafe fn(*mut TestWithIsolateAndZone),
    pub SetUp: unsafe fn(*mut TestWithIsolateAndZone),
    pub TearDown: unsafe fn(*mut TestWithIsolateAndZone),
    pub TestBody: unsafe fn(*mut TestWithIsolateAndZone),
    pub Setup: unsafe fn(*mut TestWithIsolateAndZone) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithIsolateAndZone_VTABLE: rt::Const<(rt::VTable<TestWithIsolateAndZone_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithIsolateAndZone_vtable {
            destroy: TestWithIsolateAndZone::dtor,
            delete: |p0| unsafe {
                TestWithIsolateAndZone::dtor(p0);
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
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
        internal_TestWithIsolate::dtor(this as *mut internal_TestWithIsolate);
    }
}

impl TestWithContextAndZone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = &raw const TestWithContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl TestWithZone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const TestWithZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin_3cb5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_356f::ctor(this as *mut WithDefaultPlatformMixin_356f);
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_3cb5_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_bool_SharedFlag.vptr =
            &raw const WithZoneMixin_3cb5_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin_9a1a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_cf04::ctor(this as *mut WithDefaultPlatformMixin_cf04);
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_9a1a_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_tuple_ValueType_SharedFlag.vptr =
            &raw const WithZoneMixin_9a1a_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin_fd04 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_TestWithParam_AddressType::ctor(
            this as *mut WithDefaultPlatformMixin_TestWithParam_AddressType,
        );
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fd04_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base_WithParamInterface_AddressType.vptr =
            &raw const WithZoneMixin_fd04_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl TestWithNativeContextAndZone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const TestWithNativeContextAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl WithZoneMixin_fcdb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_3017::ctor(this as *mut WithInternalIsolateMixin_3017);
        *(this as *mut *const rt::Table) = &raw const WithZoneMixin_fcdb_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base.base.base.base.base.base_WithParamInterface_CompileType.vptr =
            &raw const WithZoneMixin_fcdb_VTABLE.0.1.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        internal_TestWithIsolate::ctor(this as *mut internal_TestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const TestWithIsolateAndZone_VTABLE.0.0.slots as *const rt::Table;
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"WithZoneMixin".as_ptr());
    }
}

impl TestWithContextAndZone {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl TestWithZone {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl WithZoneMixin_3cb5 {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl WithZoneMixin_9a1a {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl WithZoneMixin_fd04 {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl TestWithNativeContextAndZone {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl WithZoneMixin_fcdb {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

impl TestWithIsolateAndZone {
    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { &raw mut (*this).zone_ }
}

// For GTest.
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
    let converted = NewArray_u16(array_length);
    for i in 0..array_length {
        *converted.add(i) = *source.add(i) as u16;
    }
    converted
}

#[inline]
pub unsafe fn AsciiToTwoByteString_u16_ptr(source: *const u16, length_out: *mut usize) -> *mut u16 {
    let array_length: usize = char_traits_u16::length(source).wrapping_add(1);
    let converted = NewArray_u16(array_length);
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
) -> DirectHandle_String_ {
    v8_TestWithIsolate::MakeName_Isolate_ptr(isolate, str_, suffix)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTransitionsAccessor {
    pub base: TransitionsAccessor,
}

impl TestTransitionsAccessor {
    #[inline]
    pub unsafe fn new(isolate: *mut crate::src::execution::isolate::Isolate, map: DirectHandle_Map) -> Self {
        Self { base: TransitionsAccessor::new(isolate, map.op_deref(), false) }
    }

    // Expose internals for tests.
    #[inline]
    pub unsafe fn IsUninitializedEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) as i32
            == TransitionsAccessor::kUninitialized as i32
    }

    #[inline]
    pub unsafe fn IsWeakRefEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) as i32 == TransitionsAccessor::kWeakRef as i32
    }

    #[inline]
    pub unsafe fn IsFullTransitionArrayEncoding(this: *mut Self) -> bool {
        TransitionsAccessor::encoding(this as *mut TransitionsAccessor) as i32
            == TransitionsAccessor::kFullTransitionArray as i32
    }

    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { TransitionsAccessor::Capacity(this as *mut TransitionsAccessor) }

    #[inline]
    pub unsafe fn transitions(this: *mut Self) -> Tagged_TransitionArray {
        TransitionsAccessor::transitions(this as *mut TransitionsAccessor)
    }
}

// Helper class that allows to write tests in a slot size independent manner.
// Use helper.slot(X) to get X'th slot identifier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackVectorHelper {
    pub vector_: Handle_FeedbackVector,
    pub slots_: vector_FeedbackSlot,
}

impl rt::Destroy for FeedbackVectorHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut FeedbackVectorHelper) { FeedbackVectorHelper::dtor(this) }
}

impl FeedbackVectorHelper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_FeedbackSlot::dtor(&raw mut (*this).slots_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, vector: Handle_FeedbackVector) {
        (*this).vector_ = vector;
        (*this).slots_ = vector_FeedbackSlot::new();
        let slot_count =
            *SafeHeapObjectSize::base_value_a903e(&mut FeedbackVector::length(vector.op_arrow().op_arrow()));
        vector_FeedbackSlot::reserve(&raw mut (*this).slots_, slot_count as usize);
        let no_gc = DisallowGarbageCollection::new();
        let mut iter = FeedbackMetadataIterator::new_Tagged_FeedbackMetadata(
            FeedbackVector::metadata(vector.op_arrow().op_arrow()),
            no_gc,
        );
        while FeedbackMetadataIterator::HasNext(&raw const iter) {
            let slot = FeedbackMetadataIterator::Next(&raw mut iter);
            vector_FeedbackSlot::push_back(&raw mut (*this).slots_, &raw const slot);
        }
    }

    #[inline]
    pub unsafe fn vector(this: *mut Self) -> DirectHandle_FeedbackVector {
        DirectHandle_FeedbackVector::new_FeedbackVector((*this).vector_)
    }

    // Returns slot identifier by numerical index.
    #[inline]
    pub unsafe fn slot(this: *const Self, index: i32) -> FeedbackSlot {
        *vector_FeedbackSlot::op_index(&raw const (*this).slots_, index as usize)
    }

    // Returns the number of slots in the feedback vector.
    #[inline]
    pub unsafe fn slot_count(this: *const Self) -> i32 { vector_FeedbackSlot::size(&raw const (*this).slots_) as i32 }
}

pub unsafe fn NewFeedbackVector_FeedbackVectorSpec(
    isolate: *mut crate::src::execution::isolate::Isolate,
    spec_: *mut FeedbackVectorSpec,
) -> Handle_FeedbackVector {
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
        Vector_const_i8,
        string_view,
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
    pub unsafe fn CodeMoveEvent(this: *mut Self, from: Tagged_InstructionStream, to: Tagged_InstructionStream) {}

    #[inline]
    pub unsafe fn BytecodeMoveEvent(this: *mut Self, from: Tagged_BytecodeArray, to: Tagged_BytecodeArray) {}

    #[inline]
    pub unsafe fn CodeDisableOptEvent(
        this: *mut Self,
        code: DirectHandle_AbstractCode,
        shared: DirectHandle_SharedFunctionInfo,
    ) {
    }

    #[inline]
    pub unsafe fn LogRecordedBuffer_Tagged_AbstractCode(
        this: *mut Self,
        code: Tagged_AbstractCode,
        maybe_shared: MaybeDirectHandle_SharedFunctionInfo,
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
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        let it = unordered_map_string_unique_ptr_Entry::find(&raw const (*this).entries_, name);
        rt::check!(
            !op_eq___hash_map_const_iterator_adad_ref(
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
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
        !op_eq___hash_map_const_iterator_adad_ref(
            unordered_map_string_unique_ptr_Entry::find(&raw const (*this).entries_, name),
            unordered_map_string_unique_ptr_Entry::end_const(&raw const (*this).entries_),
        )
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex_));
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
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }
}
