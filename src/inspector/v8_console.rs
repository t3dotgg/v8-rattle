// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console.cc, src/inspector/v8-console.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::RemoteObject;
use crate::include::cppgc::allocation::{ConstructWithIsolate, make_garbage_collected_5};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::{CppHeap, TraceTraitTracedReference};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_inspector::StringView;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{DONT_ENUM, NONE, Object, ObjectWrappable, ObjectWrapperTypeInfo, SideEffectType};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Boolean, Name, NewStringType, Primitive, PrimitiveArray, String, null, undefined};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::array::to_array;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::set::SetStringView;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_409_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithArgs;
use crate::opaque::StrongMemberTag;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::check_not_null;
use crate::src::base::macros::{Use, use_};
use crate::src::common::globals::MAX_INT;
use crate::src::debug::debug_interface::{
    get_inspector, is_api_function_with_side_effects, record_async_stack_tagging_create_task_call,
};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, String16Builder, add};
use crate::src::inspector::string_util::{
    to_protocol_string, to_protocol_string_with_type_check, to_v8_string, to_v8_string_internalized_str,
};
use crate::src::inspector::v8_console_message::{ConsoleAPIType, V8ConsoleMessage, V8ConsoleMessageStorage};
use crate::src::inspector::v8_debugger::{V8Debugger, WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointSource, V8DebuggerAgentImpl};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_profiler_agent_impl::V8ProfilerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::v8_value_utils::{create_data_property, create_data_property_array};
use crate::src::sandbox::cppheap_pointer_tag::{
    INSPECTOR_COMMAND_LINE_API_DATA_TAG, INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG, INSPECTOR_V8_CONSOLE_TAG,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::ConstructWithObject;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_inspector::{V8InspectorClient, V8InspectorSessionInspectable};
#[cfg(feature = "libv8.so")]
use crate::include::cppgc::trace_trait::Trace;

/// Console API
/// https://console.spec.whatwg.org/#console-namespace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console {
    pub base: ConsoleDelegate,
    pub m_inspector: *mut V8InspectorImpl,
    /// We cache the task template for the async stack tagging API for faster
    /// instantiation. Use `taskTemplate()` to retrieve the lazily created
    /// template.
    pub m_task_template: TracedReference<ObjectTemplate>,
}

impl V8Console {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConsoleDelegate::destroy(this as *mut ConsoleDelegate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandLineAPIScope {
    pub m_isolate: *mut Isolate,
    pub m_context: Global<Context>,
    pub m_global: Global<Object>,
    pub m_data: BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandLineAPIScopeData {
    pub m_command_line_api: TracedReference<Object>,
    pub m_installed_methods: TracedReference<PrimitiveArray>,
}

impl CommandLineAPIScopeData {
    pub const POINTER_TAG: CppHeapPointerTag = INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG;

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, command_line_api: Local<Object>) {
        TracedReference::<Object>::construct_with_isolate(
            &raw mut (*this).m_command_line_api,
            isolate,
            command_line_api,
        );
        (*this).m_installed_methods = TracedReference::<PrimitiveArray>::new();
    }

    #[inline]
    pub unsafe fn command_line_api(this: *const Self, isolate: *mut Isolate) -> Local<Object> {
        BasicTracedReference::<Object>::get(&raw const (*this).m_command_line_api.base, isolate)
    }

    #[inline]
    pub unsafe fn clear_command_line_api(this: *mut Self) {
        TracedReferenceBase::reset(&raw mut (*this).m_command_line_api.base.base);
    }

    #[inline]
    pub unsafe fn installed_methods(this: *const Self, isolate: *mut Isolate) -> Local<PrimitiveArray> {
        BasicTracedReference::<PrimitiveArray>::get(&raw const (*this).m_installed_methods.base, isolate)
    }

    #[inline]
    pub unsafe fn set_installed_methods(
        this: *mut Self,
        isolate: *mut Isolate,
        installed_methods: Local<PrimitiveArray>,
    ) {
        TracedReference::<PrimitiveArray>::reset(
            &raw mut (*this).m_installed_methods,
            isolate,
            &raw const installed_methods,
        );
    }
}

impl CommandLineAPIScope {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).m_isolate }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).m_context.base, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn global(this: *const Self) -> Local<Object> {
        PersistentBase::<Object>::get(&raw const (*this).m_global.base, Self::isolate(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandLineAPIData {
    pub m_console: BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub m_session_id: i32,
}

impl CommandLineAPIData {
    pub const POINTER_TAG: CppHeapPointerTag = INSPECTOR_COMMAND_LINE_API_DATA_TAG;

    #[inline]
    pub unsafe fn construct(this: *mut Self, console: *mut V8Console, session_id: i32) {
        <BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).m_console,
            console,
        );
        (*this).m_session_id = session_id;
    }

    #[inline]
    pub unsafe fn console(this: *const Self) -> *mut V8Console {
        <BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(&raw const (*this).m_console)
    }

    #[inline]
    pub unsafe fn session_id(this: *const Self) -> i32 { (*this).m_session_id }
}

impl V8Console {
    pub const POINTER_TAG: CppHeapPointerTag = INSPECTOR_V8_CONSOLE_TAG;

    #[inline]
    pub unsafe fn clear_inspector(this: *mut Self) {
        (*this).m_inspector = std::ptr::null_mut::<V8InspectorImpl>();
        TracedReferenceBase::reset(&raw mut (*this).m_task_template.base.base);
    }

    #[inline]
    pub unsafe fn call_create_task(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::create_task(console, info);
    }

    #[inline]
    pub unsafe fn call_memory_getter_callback(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::memory_getter_callback(console, info);
    }

    #[inline]
    pub unsafe fn call_memory_setter_callback(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::memory_setter_callback(console, info);
    }

    #[inline]
    pub unsafe fn call_copy_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::copy_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_debug_function_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::debug_function_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspect_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspect_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspected_object0(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspected_object0(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspected_object1(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspected_object1(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspected_object2(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspected_object2(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspected_object3(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspected_object3(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_inspected_object4(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::inspected_object4(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_keys_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::keys_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_last_evaluation_result_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::last_evaluation_result_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_monitor_function_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::monitor_function_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_query_objects_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::query_objects_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_undebug_function_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::undebug_function_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_unmonitor_function_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::unmonitor_function_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_values_callback(info: *const FunctionCallbackInfo<Value>) {
        let data = CppHeapExternal::value::<CommandLineAPIData>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = CommandLineAPIData::console(data);
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        Self::values_callback(console, info, CommandLineAPIData::session_id(data));
    }

    #[inline]
    pub unsafe fn call_clear(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::clear(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_dir(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::dir(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_dir_xml(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::dir_xml(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_profile(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::profile(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_profile_end(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::profile_end(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn call_table(info: *const FunctionCallbackInfo<Value>) {
        let console = CppHeapExternal::value::<Self>(
            Local::<CppHeapExternal>::arrow(&FunctionCallbackInfo::<Value>::data_v2(info).as_cpp_heap_external()),
            FunctionCallbackInfo::<Value>::get_isolate(info),
            CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG),
        );
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!((*console).m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        Self::table(console, args, &ConsoleContext::new());
    }

    #[inline]
    pub unsafe fn inspected_object0(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        Self::inspected_object(this, info, session_id, 0);
    }

    #[inline]
    pub unsafe fn inspected_object1(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        Self::inspected_object(this, info, session_id, 1);
    }

    #[inline]
    pub unsafe fn inspected_object2(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        Self::inspected_object(this, info, session_id, 2);
    }

    #[inline]
    pub unsafe fn inspected_object3(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        Self::inspected_object(this, info, session_id, 3);
    }

    #[inline]
    pub unsafe fn inspected_object4(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        Self::inspected_object(this, info, session_id, 4);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleVtable {
    pub trace: unsafe fn(*const V8Console, *mut Visitor),
    pub debug: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub error: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub info: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub log: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub warn: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir_xml: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub table: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub trace_2: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_collapsed: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_end: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub clear: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub count: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub count_reset: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub assert_: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile_end: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_log: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_end: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_stamp: unsafe fn(*mut V8Console, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut V8Console),
    pub delete: unsafe fn(*mut V8Console),
}

#[cfg(not(feature = "libv8.so"))]
pub static V8_CONSOLE_VTABLE: rt::Const<(rt::VTable<V8ConsoleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8ConsoleVtable {
        trace: V8Console::trace,
        debug: V8Console::debug,
        error: V8Console::error,
        info: V8Console::info,
        log: V8Console::log,
        warn: V8Console::warn,
        dir: V8Console::dir,
        dir_xml: V8Console::dir_xml,
        table: V8Console::table,
        trace_2: V8Console::trace_console_call_arguments,
        group: V8Console::group,
        group_collapsed: V8Console::group_collapsed,
        group_end: V8Console::group_end,
        clear: V8Console::clear,
        count: V8Console::count,
        count_reset: V8Console::count_reset,
        assert_: V8Console::assert,
        profile: V8Console::profile,
        profile_end: V8Console::profile_end,
        time: V8Console::time,
        time_log: V8Console::time_log,
        time_end: V8Console::time_end,
        time_stamp: V8Console::time_stamp,
        destroy: V8Console::destroy,
        delete: |p0| unsafe {
            V8Console::destroy(p0);
            GarbageCollected::<V8Console>::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(CommandLineAPIScopeData as ConstructWithIsolate<Isolate, Local<Object>>: construct(this: *mut Self, isolate: *mut Isolate, command_line_api: Local<Object>) = Self::construct);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(CommandLineAPIData as ConstructWithIsolate<V8Console, i32>: construct(this: *mut Self, console: *mut V8Console, session_id: i32) = Self::construct);

/// Each JS task object created via `console.createTask` has a corresponding
/// `TaskInfo` object on the C++ side (in a 1:1 relationship).
///
/// `TaskInfo` is an Oilpan object wrapped in the JS task object.
///
/// `TaskInfo` holds all the necessary information we need to properly cancel
/// the corresponding async task when the JS task object gets GC'ed and its
/// destructor runs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskInfo {
    pub base: ObjectWrappable,
    /// We store an off-heap pointer to the isolate so we can safely look up the
    /// inspector during ~TaskInfo() via v8::debug::get_inspector(m_isolate).
    /// Dereferencing m_console during sweeping is prohibited by Oilpan rules
    /// since V8Console is an on-heap object that might have already been swept.
    /// Furthermore, get_inspector provides robust protection against teardown
    /// races: if the inspector shuts down before TaskInfo is destructed, V8
    /// automatically clears the isolate's inspector pointer, ensuring
    /// get_inspector safely returns nullptr.
    pub m_isolate: *mut Isolate,
    pub m_console: BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    /// Task IDs must be unique across the entire process, but they are generated
    /// in multiple places (e.g. in Blink), making synchronization complex. To
    /// avoid coordinated ID generation, we use the memory allocator as an ID
    /// generator by using an allocation address as the ID. In principle, we could
    /// use the `this` pointer, but since TaskInfo is an Oilpan object, a future
    /// moving GC could cause the `this` pointer address to change over time.
    /// Therefore, we perform the smallest possible allocation and use the address
    /// of that memory. It is stored in a std::unique_ptr so that the memory gets
    /// deallocated eventually.
    pub m_id: unique_ptr<i8, default_delete<i8>>,
}

impl TaskInfo {
    /// For these task IDs we duplicate the ID logic from blink and use even
    /// pointers compared to the odd IDs we use for promises. This guarantees that
    /// we don't have any conflicts between task IDs.
    #[inline]
    pub unsafe fn id(this: *const Self) -> *mut rt::c_void { (((*this).m_id.get() as usize) << 1) as *mut rt::c_void }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskInfoVtable {
    pub destroy: unsafe fn(*mut TaskInfo),
    pub delete: unsafe fn(*mut TaskInfo),
    pub get_human_readable_name: unsafe fn(*const TaskInfo) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const TaskInfo) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const TaskInfo, *mut Visitor),
}

#[cfg(not(feature = "libv8.so"))]
pub static TASK_INFO_VTABLE: rt::Const<(rt::VTable<TaskInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskInfoVtable {
        destroy: TaskInfo::destroy,
        delete: |p0| unsafe {
            TaskInfo::destroy(p0);
            GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: |p0| unsafe { ObjectWrappable::get_human_readable_name(p0 as *const ObjectWrappable) },
        get_wrapper_type_info: |p0| unsafe { ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable) },
        trace: TaskInfo::trace,
    },
},));

pub unsafe fn console_context_to_string(
    ret: *mut String16,
    isolate: *mut Isolate,
    console_context: *const ConsoleContext,
) {
    if (*console_context).id() == 0 {
        *ret = String16::new();
        return;
    }
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, String16);
        rt::temp!(t_4, String16);
        String16::add(
            t_3.p(),
            {
                to_protocol_string(t.p(), isolate, (*console_context).name());
                t.live()
            },
            {
                String16::construct_from_str(t_2.p(), c"#".as_ptr());
                t_2.live()
            },
        );
        String16::add(ret, t_3.live(), {
            String16::from_integer(t_4.p(), (*console_context).id());
            t_4.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleHelper {
    pub m_info: *const ConsoleCallArguments,
    pub m_console_context: *const ConsoleContext,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_inspected_context: shared_ptr<InspectedContext>,
}

impl ConsoleHelper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<InspectedContext>>::destroy(&raw mut (*this).m_inspected_context);
    }

    #[inline]
    pub unsafe fn new(
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
        inspector: *mut V8InspectorImpl,
    ) -> Self {
        Self {
            m_info: info,
            m_console_context: console_context,
            m_inspector: inspector,
            m_inspected_context: <shared_ptr<InspectedContext>>::new(),
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { V8InspectorImpl::isolate((*this).m_inspector) }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Local<Context> { Isolate::get_current_context(Self::isolate(this)) }

    #[inline]
    pub unsafe fn context_id(this: *const Self) -> i32 {
        InspectedContext::context_id_with_context(Self::context(this))
    }

    #[inline]
    pub unsafe fn group_id(this: *const Self) -> i32 {
        V8InspectorImpl::context_group_id_i32((*this).m_inspector, Self::context_id(this))
    }

    #[inline]
    pub unsafe fn injected_script(this: *mut Self, session_id: i32) -> shared_ptr<InjectedScript> {
        <shared_ptr<InspectedContext>>::assign_move(
            &raw mut (*this).m_inspected_context,
            &mut rt::scoped(V8InspectorImpl::get_context_with_context_id(
                (*this).m_inspector,
                Self::group_id(this),
                Self::context_id(this),
            ))
            .0,
        );
        if !(*this).m_inspected_context.to_bool() {
            return <shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        InspectedContext::get_injected_script((*this).m_inspected_context.arrow(), session_id)
    }

    #[inline]
    pub unsafe fn session(this: *mut Self, session_id: i32) -> *mut V8InspectorSessionImpl {
        V8InspectorImpl::session_by_id((*this).m_inspector, Self::group_id(this), session_id)
    }

    /// Returns the console message storage for the current context group, or
    /// nullptr if the current context is not (or no longer) associated with any
    /// context group. The latter can happen for example when user JavaScript
    /// (i.e. a `toString()` method on a label argument) causes the embedder to
    /// destroy the current context. In that case we must not create a storage
    /// for the (invalid) context group 0, since that would never be cleaned up.
    #[inline]
    pub unsafe fn console_message_storage(this: *mut Self) -> *mut V8ConsoleMessageStorage {
        let context_group_id = Self::group_id(this);
        if context_group_id == 0 {
            return std::ptr::null_mut::<V8ConsoleMessageStorage>();
        }
        V8InspectorImpl::ensure_console_message_storage((*this).m_inspector, context_group_id)
    }

    #[inline]
    pub unsafe fn report_call(this: *mut Self, type_: ConsoleAPIType) {
        if ConsoleCallArguments::length((*this).m_info) == 0 {
            return;
        }
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(Self::isolate(this)));
        LocalVector::<Value>::reserve(&raw mut arguments, ConsoleCallArguments::length((*this).m_info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::index((*this).m_info, i));
            i += 1;
        }
        Self::report_call_with_arguments(
            this,
            type_,
            span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn report_call_with_default_argument(this: *mut Self, type_: ConsoleAPIType, message: *const String16) {
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(Self::isolate(this)));
        LocalVector::<Value>::reserve(&raw mut arguments, ConsoleCallArguments::length((*this).m_info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::index((*this).m_info, i));
            i += 1;
        }
        if ConsoleCallArguments::length((*this).m_info) == 0 {
            LocalVector::<Value>::push_back(
                &raw mut arguments,
                Local::<Value>::from_local(to_v8_string(Self::isolate(this), message)),
            );
        }
        Self::report_call_with_arguments(
            this,
            type_,
            span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn report_call_and_replace_first_argument(
        this: *mut Self,
        type_: ConsoleAPIType,
        message: *const String16,
    ) {
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(Self::isolate(this)));
        LocalVector::<Value>::push_back(
            &raw mut arguments,
            Local::<Value>::from_local(to_v8_string(Self::isolate(this), message)),
        );
        let mut i: i32 = 1;
        while i < ConsoleCallArguments::length((*this).m_info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::index((*this).m_info, i));
            i += 1;
        }
        Self::report_call_with_arguments(
            this,
            type_,
            span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments),
        );
    }

    #[inline]
    pub unsafe fn report_call_with_argument(this: *mut Self, type_: ConsoleAPIType, message: *const String16) {
        let mut arguments = to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local(
            to_v8_string(Self::isolate(this), message),
        )]);
        Self::report_call_with_arguments(
            this,
            type_,
            span::<Local<Value>, *const Local<Value>>::from_array_mut::<1>(&raw mut arguments),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn report_call_with_arguments(
        this: *mut Self,
        type_: ConsoleAPIType,
        arguments: span<Local<Value>, *const Local<Value>>,
    ) {
        if Self::group_id(this) == 0 {
            return;
        }
        // Depending on the type of the console message, we capture only parts of
        // the stack trace, or no stack trace at all.
        rt::scoped!(unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>, stack_trace = unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new());
        match type_ {
            ConsoleAPIType::Trace => {
                // The purpose of `console.trace()` is to output a stack trace to the
                // developer tools console, therefore we should always strive to
                // capture a full stack trace, even before any debugger is attached.
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move::<(), (), ()>(
                    &raw mut stack_trace,
                    &mut rt::scoped(V8Debugger::capture_stack_trace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        true,
                    ))
                    .0,
                );
            }
            ConsoleAPIType::TimeEnd => {
                // The `console.time()` and `console.timeEnd()` APIs are meant for
                // performance investigations, and therefore it's important to reduce
                // the total overhead of these calls, but also make sure these APIs
                // have consistent performance overhead. In order to guarantee that,
                // we always capture only the top frame, otherwise the performance
                // characteristics of `console.timeEnd()` would differ based on the
                // current call depth, which would skew the results.
                //
                // See https://crbug.com/41433391 for more information.
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move::<(), (), ()>(
                    &raw mut stack_trace,
                    &mut rt::scoped(V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1)).0,
                );
            }
            _ => {
                // All other APIs get a full stack trace only when the debugger is
                // attached, otherwise record only the top frame.
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move::<(), (), ()>(
                    &raw mut stack_trace,
                    &mut rt::scoped(V8Debugger::capture_stack_trace(
                        V8InspectorImpl::debugger((*this).m_inspector),
                        false,
                    ))
                    .0,
                );
            }
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, message = {
            rt::temp!(t, String16);
            V8ConsoleMessage::create_for_console_api(Self::context(this), Self::context_id(this), Self::group_id(this), (*this).m_inspector, V8InspectorClient::dyn_current_time_ms(V8InspectorImpl::client((*this).m_inspector)), type_, arguments, {
                console_context_to_string(t.p(), Self::isolate(this), (*this).m_console_context);
                t.live()
            }, unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::new_move(&raw mut stack_trace))
        });
        if Self::group_id(this) == 0 {
            return;
        }
        V8ConsoleMessageStorage::add_message(
            Self::console_message_storage(this),
            unique_ptr::<V8ConsoleMessage, default_delete<V8ConsoleMessage>>::new_move(&raw mut message),
        );
    }

    /// Returns the first argument converted to a string, or "default" if the
    /// first argument is missing or undefined. Returns an empty MaybeLocal if
    /// the conversion throws an exception or terminates execution.
    #[inline]
    pub unsafe fn first_arg_to_string(this: *mut Self) -> MaybeLocal<String> {
        if ConsoleCallArguments::length((*this).m_info) > 0 {
            let arg = ConsoleCallArguments::index((*this).m_info, 0);
            if Value::is_string(Local::<Value>::arrow(&raw const arg)) {
                return MaybeLocal::from_local(arg.as_string());
            }
            if !Value::is_undefined(Local::<Value>::arrow(&raw const arg)) {
                return Value::to_string(Local::<Value>::arrow(&raw const arg), Self::context(this));
            }
        }
        MaybeLocal::from_local(to_v8_string_internalized_str(Self::isolate(this), c"default".as_ptr()))
    }

    #[inline]
    pub unsafe fn first_arg_as_object(this: *mut Self) -> MaybeLocal<Object> {
        if ConsoleCallArguments::length((*this).m_info) < 1
            || !Value::is_object(Local::<Value>::arrow(&ConsoleCallArguments::index((*this).m_info, 0)))
        {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(ConsoleCallArguments::index((*this).m_info, 0).as_())
    }

    #[inline]
    pub unsafe fn first_arg_as_function(this: *mut Self) -> MaybeLocal<Function> {
        if ConsoleCallArguments::length((*this).m_info) < 1
            || !Value::is_function(Local::<Value>::arrow(&ConsoleCallArguments::index((*this).m_info, 0)))
        {
            return MaybeLocal::new();
        }
        let mut func = ConsoleCallArguments::index((*this).m_info, 0).as_function();
        while Value::is_function(Local::<Value>::arrow(&Function::get_bound_function(Local::<Function>::arrow(
            &raw const func,
        )))) {
            func = Function::get_bound_function(Local::<Function>::arrow(&raw const func)).as_function();
        }
        MaybeLocal::from_local(func)
    }

    #[inline]
    pub unsafe fn for_each_session(
        this: *mut Self,
        callback: *mut function<*const __policy_storage, *mut V8InspectorSessionImpl>,
    ) {
        V8InspectorImpl::for_each_session((*this).m_inspector, Self::group_id(this), callback);
    }
}

impl rt::Destroy for ConsoleHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleHelper) { ConsoleHelper::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_bound_function_property(
    context: Local<Context>,
    console: Local<Object>,
    data: Local<Data>,
    name: *const i8,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) {
    let func_name = to_v8_string_internalized_str(Isolate::get_current(), name);
    let mut func = Local::<Function>::new();
    if !MaybeLocal::<Function>::to_local(
        &Function::make(context, callback, data, 0, ConstructorBehavior::Throw, side_effect_type),
        &raw mut func,
    ) {
        return;
    }
    Function::set_name(Local::<Function>::arrow(&raw const func), func_name);
    create_data_property(
        context,
        console,
        Local::<Name>::from_local(func_name),
        Local::<Value>::from_local_function(func),
    );
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InspectRequest {
    Regular,
    CopyToClipboard,
    QueryObjects,
}

impl V8Console {
    pub unsafe fn construct(this: *mut Self, inspector: *mut V8InspectorImpl) {
        *(this as *mut ConsoleDelegate) = ConsoleDelegate::new();
        (*this).base.base.vptr = rt::table!(V8_CONSOLE_VTABLE);
        (*this).m_inspector = inspector;
        (*this).m_task_template = TracedReference::<ObjectTemplate>::new();
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(V8Console as ConstructWithObject<*mut V8InspectorImpl>: construct(this: *mut Self, inspector: *mut V8InspectorImpl) = Self::construct);

impl V8Console {
    pub unsafe fn debug(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Debug,
        );
    }

    pub unsafe fn error(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Error,
        );
    }

    pub unsafe fn info(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Info,
        );
    }

    pub unsafe fn log(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Log,
        );
    }

    pub unsafe fn warn(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Warning,
        );
    }

    pub unsafe fn dir(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Dir,
        );
    }

    pub unsafe fn dir_xml(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::DirXML,
        );
    }

    pub unsafe fn table(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        ConsoleHelper::report_call(
            &mut rt::scoped(ConsoleHelper::new(info, console_context, (*this).m_inspector)).0,
            ConsoleAPIType::Table,
        );
    }

    pub unsafe fn trace_console_call_arguments(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        {
            rt::temp!(t, ConsoleHelper);
            rt::temp!(t_2, String16);
            *t.p() = ConsoleHelper::new(info, console_context, (*this).m_inspector);
            ConsoleHelper::report_call_with_default_argument(t.live(), ConsoleAPIType::Trace, {
                String16::construct_from_str(t_2.p(), c"console.trace".as_ptr());
                t_2.live()
            });
        }
    }

    pub unsafe fn group(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        {
            rt::temp!(t, ConsoleHelper);
            rt::temp!(t_2, String16);
            *t.p() = ConsoleHelper::new(info, console_context, (*this).m_inspector);
            ConsoleHelper::report_call_with_default_argument(t.live(), ConsoleAPIType::StartGroup, {
                String16::construct_from_str(t_2.p(), c"console.group".as_ptr());
                t_2.live()
            });
        }
    }

    pub unsafe fn group_collapsed(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        {
            rt::temp!(t, ConsoleHelper);
            rt::temp!(t_2, String16);
            *t.p() = ConsoleHelper::new(info, console_context, (*this).m_inspector);
            ConsoleHelper::report_call_with_default_argument(t.live(), ConsoleAPIType::StartGroupCollapsed, {
                String16::construct_from_str(t_2.p(), c"console.groupCollapsed".as_ptr());
                t_2.live()
            });
        }
    }

    pub unsafe fn group_end(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        {
            rt::temp!(t, ConsoleHelper);
            rt::temp!(t_2, String16);
            *t.p() = ConsoleHelper::new(info, console_context, (*this).m_inspector);
            ConsoleHelper::report_call_with_default_argument(t.live(), ConsoleAPIType::EndGroup, {
                String16::construct_from_str(t_2.p(), c"console.groupEnd".as_ptr());
                t_2.live()
            });
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn clear(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        if ConsoleHelper::group_id(&raw const helper) == 0 {
            return;
        }
        V8InspectorClient::dyn_console_clear(
            V8InspectorImpl::client((*this).m_inspector),
            ConsoleHelper::group_id(&raw const helper),
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"console.clear".as_ptr());
            ConsoleHelper::report_call_with_default_argument(&raw mut helper, ConsoleAPIType::Clear, t.live());
        }
    }

    pub unsafe fn count(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut v8_label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut v8_label) {
            return;
        }
        rt::object!(String16, label = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), v8_label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let mut count: i32 = 0;
        let storage = ConsoleHelper::console_message_storage(&raw mut helper);
        if !storage.is_null() {
            count = V8ConsoleMessageStorage::count(
                storage,
                ConsoleHelper::context_id(&raw const helper),
                (*console_context).id(),
                label,
            );
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                rt::temp!(t_4, String16);
                String16::add(
                    t_4.p(),
                    {
                        String16::add(t_2.p(), label, {
                            String16::construct_from_str(t.p(), c": ".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    },
                    {
                        String16::from_integer(t_3.p(), count);
                        t_3.live()
                    },
                );
                ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::Count, t_4.live());
            }
        }
    }

    pub unsafe fn count_reset(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut v8_label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut v8_label) {
            return;
        }
        rt::object!(String16, label = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), v8_label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::console_message_storage(&raw mut helper);
        if !storage.is_null()
            && !V8ConsoleMessageStorage::count_reset(
                storage,
                ConsoleHelper::context_id(&raw const helper),
                (*console_context).id(),
                label,
            )
        {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                String16::add(
                    t_3.p(),
                    {
                        add(t.p(), c"Count for '".as_ptr(), label);
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), c"' does not exist".as_ptr());
                        t_2.live()
                    },
                );
                ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::Warning, t_3.live());
            }
        }
    }

    pub unsafe fn assert(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(isolate));
        let mut i: i32 = 1;
        while i < ConsoleCallArguments::length(info) {
            LocalVector::<Value>::push_back(&raw mut arguments, ConsoleCallArguments::index(info, i));
            i += 1;
        }
        if ConsoleCallArguments::length(info) < 2 {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"console.assert".as_ptr());
                LocalVector::<Value>::push_back(
                    &raw mut arguments,
                    Local::<Value>::from_local(to_v8_string(isolate, t.live())),
                );
            }
        }
        ConsoleHelper::report_call_with_arguments(
            &raw mut helper,
            ConsoleAPIType::Assert,
            span::<Local<Value>, *const Local<Value>>::from_r_value(&raw mut arguments),
        );
        if ConsoleHelper::group_id(&raw const helper) == 0 || Isolate::is_execution_terminating(isolate) {
            return;
        }
        V8Debugger::break_program_on_assert(
            V8InspectorImpl::debugger((*this).m_inspector),
            ConsoleHelper::group_id(&raw const helper),
        );
    }

    pub unsafe fn profile(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut v8_title = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut v8_title) {
            return;
        }
        rt::object!(String16, title = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), v8_title));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ProfileClosure>(
                t.p(),
                ProfileClosure { title },
            );
            ConsoleHelper::for_each_session(&raw mut helper, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileClosure {
    pub title: *mut String16,
}

impl ProfileClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::profiler_agent(session).is_null() {
            V8ProfilerAgentImpl::console_profile(V8InspectorSessionImpl::profiler_agent(session), (*this).title);
        }
    }
}

rt::forward!(ProfileClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8Console {
    pub unsafe fn profile_end(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut v8_title = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut v8_title) {
            return;
        }
        rt::object!(String16, title = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), v8_title));
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ProfileEndClosure>(
                t.p(),
                ProfileEndClosure { title },
            );
            ConsoleHelper::for_each_session(&raw mut helper, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfileEndClosure {
    pub title: *mut String16,
}

impl ProfileEndClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if !V8InspectorSessionImpl::profiler_agent(session).is_null() {
            V8ProfilerAgentImpl::console_profile_end(V8InspectorSessionImpl::profiler_agent(session), (*this).title);
        }
    }
}

rt::forward!(ProfileEndClosure as CallWithArgs<*mut V8InspectorSessionImpl, ()>: call(this: *const Self, session: *mut V8InspectorSessionImpl) = Self::call);

impl V8Console {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut label) {
            return;
        }
        rt::object!(
            String16,
            protocol_label = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), label)
        );
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::console_message_storage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        if !V8ConsoleMessageStorage::time(
            storage,
            ConsoleHelper::context_id(&raw const helper),
            (*console_context).id(),
            protocol_label,
        ) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                String16::add(
                    t_3.p(),
                    {
                        add(t.p(), c"Timer '".as_ptr(), protocol_label);
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), c"' already exists".as_ptr());
                        t_2.live()
                    },
                );
                ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::Warning, t_3.live());
            }
            return;
        }
        V8InspectorClient::dyn_console_time(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorImpl::isolate((*this).m_inspector),
            label,
        );
    }

    pub unsafe fn time_log(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut label) {
            return;
        }
        rt::object!(
            String16,
            protocol_label = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), label)
        );
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::console_message_storage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        let mut elapsed = V8ConsoleMessageStorage::time_log(
            storage,
            ConsoleHelper::context_id(&raw const helper),
            (*console_context).id(),
            protocol_label,
        );
        if !elapsed.base.base.base.base.base.has_value() {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                String16::add(
                    t_3.p(),
                    {
                        add(t.p(), c"Timer '".as_ptr(), protocol_label);
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), c"' does not exist".as_ptr());
                        t_2.live()
                    },
                );
                ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::Warning, t_3.live());
            }
            return;
        }
        let mut message = rt::room!(String16);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            rt::temp!(t_5, String16);
            String16::add(
                t_4.p(),
                {
                    String16::add(t_2.p(), protocol_label, {
                        String16::construct_from_str(t.p(), c": ".as_ptr());
                        t.live()
                    });
                    t_2.live()
                },
                {
                    String16::from_double(t_3.p(), *optional::<f64>::value_mut(&raw mut elapsed));
                    t_3.live()
                },
            );
            String16::add(&raw mut message, t_4.live(), {
                String16::construct_from_str(t_5.p(), c" ms".as_ptr());
                t_5.live()
            });
        }
        let _message = rt::guard(&raw mut message);
        ConsoleHelper::report_call_and_replace_first_argument(&raw mut helper, ConsoleAPIType::Log, &raw const message);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_end(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut label) {
            return;
        }
        rt::object!(
            String16,
            protocol_label = to_protocol_string(V8InspectorImpl::isolate((*this).m_inspector), label)
        );
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = ConsoleHelper::console_message_storage(&raw mut helper);
        if storage.is_null() {
            return;
        }
        let mut elapsed = V8ConsoleMessageStorage::time_end(
            storage,
            ConsoleHelper::context_id(&raw const helper),
            (*console_context).id(),
            protocol_label,
        );
        if !elapsed.base.base.base.base.base.has_value() {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, String16);
                String16::add(
                    t_3.p(),
                    {
                        add(t.p(), c"Timer '".as_ptr(), protocol_label);
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), c"' does not exist".as_ptr());
                        t_2.live()
                    },
                );
                ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::Warning, t_3.live());
            }
            return;
        }
        V8InspectorClient::dyn_console_time_end(
            V8InspectorImpl::client((*this).m_inspector),
            V8InspectorImpl::isolate((*this).m_inspector),
            label,
        );
        let mut message = rt::room!(String16);
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            rt::temp!(t_3, String16);
            rt::temp!(t_4, String16);
            rt::temp!(t_5, String16);
            String16::add(
                t_4.p(),
                {
                    String16::add(t_2.p(), protocol_label, {
                        String16::construct_from_str(t.p(), c": ".as_ptr());
                        t.live()
                    });
                    t_2.live()
                },
                {
                    String16::from_double(t_3.p(), *optional::<f64>::value_mut(&raw mut elapsed));
                    t_3.live()
                },
            );
            String16::add(&raw mut message, t_4.live(), {
                String16::construct_from_str(t_5.p(), c" ms".as_ptr());
                t_5.live()
            });
        }
        let _message = rt::guard(&raw mut message);
        ConsoleHelper::report_call_with_argument(&raw mut helper, ConsoleAPIType::TimeEnd, &raw const message);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_stamp(
        this: *mut Self,
        info: *const ConsoleCallArguments,
        console_context: *const ConsoleContext,
    ) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        let mut label = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(&ConsoleHelper::first_arg_to_string(&raw mut helper), &raw mut label) {
            return;
        }
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::new(isolate));
        LocalVector::<Value>::reserve(&raw mut args, ConsoleCallArguments::length(info) as usize);
        let mut i: i32 = 0;
        while i < ConsoleCallArguments::length(info) {
            LocalVector::<Value>::push_back(&raw mut args, ConsoleCallArguments::index(info, i));
            i += 1;
        }
        V8InspectorClient::dyn_console_time_stamp_with_args(
            V8InspectorImpl::client((*this).m_inspector),
            isolate,
            label,
            &raw const args,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// TODO(foolip): There is no spec for the Memory Info API, see blink-dev:
    /// https://groups.google.com/a/chromium.org/d/msg/blink-dev/g5YRCGpC9vs/b4OJz71NmPwJ
    pub unsafe fn memory_getter_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        let mut memory_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &V8InspectorClient::dyn_memory_info(
                V8InspectorImpl::client((*this).m_inspector),
                FunctionCallbackInfo::<Value>::get_isolate(info),
                Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
            ),
            &raw mut memory_value,
        ) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            memory_value,
        );
    }

    pub unsafe fn memory_setter_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        // We can't make the attribute readonly as it breaks existing code that relies
        // on being able to assign to console.memory in strict mode. Instead, the
        // setter just ignores the passed value.  http://crbug.com/468611
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_task(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        let mut isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        record_async_stack_tagging_create_task_call(isolate);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_string(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            || String::length(Local::<String>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_string())) == 0
        {
            Isolate::throw_error::<43, 43>(isolate, rt::literal(b"First argument must be a non-empty string.\0"));
            return;
        }
        let task = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&Self::task_template(this)),
            Isolate::get_current_context(isolate),
        ));
        let task_info =
            make_garbage_collected_5::<*mut *mut Isolate, *mut *mut Self, TaskInfo, *mut *mut Isolate, *mut Self>(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
                &raw mut isolate,
                &mut { this },
            );
        let task_id = TaskInfo::id(task_info);
        Object::wrap::<28417>(isolate, &raw const task, task_info as *mut ObjectWrappable);
        rt::object!(
            String16,
            name_argument = to_protocol_string(isolate, FunctionCallbackInfo::<Value>::index(info, 0).as_string())
        );
        let task_name =
            StringView::with_characters_u16(String16::characters16(name_argument), String16::length(name_argument));
        V8InspectorImpl::async_task_scheduled((*this).m_inspector, task_name, task_id, /* recurring */ true);
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), task);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Lazily creates m_taskTemplate and returns a local handle to it.
    /// We can't create the template upfront as to not be part of Chromium's
    /// context snapshot.
    pub unsafe fn task_template(this: *mut Self) -> Local<ObjectTemplate> {
        let isolate = V8InspectorImpl::isolate((*this).m_inspector);
        if !(*this).m_task_template.base.base.base.is_empty() {
            return BasicTracedReference::<ObjectTemplate>::get(&raw const (*this).m_task_template.base, isolate);
        }
        let cons_template = FunctionTemplate::make(
            isolate,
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
        let task_template =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const cons_template));
        let signature = Signature::make(isolate, cons_template);
        let func_template = FunctionTemplate::make(
            isolate,
            Some(TaskInfo::run_task),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const task_template) as *mut Template,
            isolate,
            c"run".as_ptr(),
            Local::<Data>::from_local_function_template(func_template),
            NONE,
        );
        TracedReference::<ObjectTemplate>::reset(&raw mut (*this).m_task_template, isolate, &raw const task_template);
        task_template
    }
}

impl TaskInfo {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, console: *mut V8Console) {
        *(this as *mut ObjectWrappable) = ObjectWrappable::new();
        (*this).base.base.vptr = rt::table!(TASK_INFO_VTABLE);
        (*this).m_isolate = isolate;
        <BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(
            &raw mut (*this).m_console,
            console,
        );
        (*this).m_id =
            unique_ptr::<i8, default_delete<i8>>::with_p(rt::new_at(rt::operator_new(size_of::<i8>()) as *mut i8, 0i8));
    }
}

rt::forward!(TaskInfo as ConstructWithIsolate<Isolate, *mut V8Console>: construct(this: *mut Self, isolate: *mut Isolate, console: *mut V8Console) = Self::construct);

impl TaskInfo {
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const TaskInfoVtable)).destroy)(this) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(TASK_INFO_VTABLE);
        let inspector = get_inspector((*this).m_isolate) as *mut V8InspectorImpl;
        if !inspector.is_null() {
            V8InspectorImpl::async_task_canceled(inspector, Self::id(this));
        }
        unique_ptr::<i8, default_delete<i8>>::destroy_3(&raw mut (*this).m_id);
        ObjectWrappable::destroy(this as *mut ObjectWrappable);
    }
}

rt::forward!(TaskInfo as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

impl TaskInfo {
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<V8Console>(visitor, &raw const (*this).m_console);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_task(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<35, 35>(isolate, rt::literal(b"First argument must be a function.\0"));
            return;
        }
        let function = FunctionCallbackInfo::<Value>::index(info, 0).as_function();
        let task = FunctionCallbackInfo::<Value>::this_(info);
        let task_info = Object::unwrap_2::<Self, 28417>(isolate, &raw const task);
        if task_info.is_null() {
            Isolate::throw_error::<36, 36>(isolate, rt::literal(b"'run' called with illegal receiver.\0"));
            return;
        }
        let console = <BasicMember<V8Console, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get(
            &raw const (*task_info).m_console,
        );
        check_not_null!(console, c"(console) != nullptr");
        if (*console).m_inspector.is_null() {
            // Inspector has been cleared, so we're in shutdown.
            return;
        }
        V8InspectorImpl::async_task_started((*console).m_inspector, Self::id(task_info));
        let mut result = Local::<Value>::new();
        if MaybeLocal::<Value>::to_local(
            &Function::call(
                Local::<Function>::arrow(&raw const function),
                Isolate::get_current_context(isolate),
                Local::<Value>::from_local_primitive(undefined(isolate)),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ),
            &raw mut result,
        ) {
            ReturnValue::<Value>::set_local::<Value>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                result,
            );
        }
        V8InspectorImpl::async_task_finished((*console).m_inspector, Self::id(task_info));
    }
}

impl CommandLineAPIData {
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<V8Console>(visitor, &raw const (*this).m_console);
    }
}

impl V8Console {
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<
            TracedReference<ObjectTemplate>,
            TraceTraitTracedReference<TracedReference<ObjectTemplate>>,
        >(visitor, &raw const (*this).m_task_template);
    }

    /// CommandLineAPI
    pub unsafe fn keys_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        ReturnValue::<Value>::set_local::<Array>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Array::make(isolate, 0),
        );
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut obj = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(&ConsoleHelper::first_arg_as_object(&raw mut helper), &raw mut obj) {
            return;
        }
        let mut names = Local::<Array>::new();
        if !MaybeLocal::<Array>::to_local(
            &Object::get_own_property_names(
                Local::<Object>::arrow(&raw const obj),
                Isolate::get_current_context(isolate),
            ),
            &raw mut names,
        ) {
            return;
        }
        ReturnValue::<Value>::set_local::<Array>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), names);
    }

    pub unsafe fn values_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        ReturnValue::<Value>::set_local::<Array>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Array::make(isolate, 0),
        );
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut obj = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(&ConsoleHelper::first_arg_as_object(&raw mut helper), &raw mut obj) {
            return;
        }
        let mut names = Local::<Array>::new();
        let context = Isolate::get_current_context(isolate);
        if !MaybeLocal::<Array>::to_local(
            &Object::get_own_property_names(Local::<Object>::arrow(&raw const obj), context),
            &raw mut names,
        ) {
            return;
        }
        let values = Array::make(isolate, Array::length(Local::<Array>::arrow(&raw const names)) as i32);
        let mut i: u32 = 0;
        while i < Array::length(Local::<Array>::arrow(&raw const names)) {
            let mut key = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const names) as *mut Object, context, i),
                &raw mut key,
            ) {
                return;
            }
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(Local::<Object>::arrow(&raw const obj), context, key),
                &raw mut value,
            ) {
                return;
            }
            if create_data_property_array(context, values, i as i32, value).is_nothing() {
                return;
            }
            i += 1;
        }
        ReturnValue::<Value>::set_local::<Array>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), values);
    }
}

pub unsafe fn set_function_breakpoint(
    helper: *mut ConsoleHelper,
    session_id: i32,
    function: Local<Function>,
    source: BreakpointSource,
    condition: Local<String>,
    enable: bool,
) {
    let session = ConsoleHelper::session(helper, session_id);
    if session.is_null() {
        return;
    }
    if !V8DebuggerAgentImpl::enabled(V8InspectorSessionImpl::debugger_agent(session)) {
        return;
    }
    if enable {
        V8DebuggerAgentImpl::set_breakpoint_for(
            V8InspectorSessionImpl::debugger_agent(session),
            function,
            condition,
            source,
        );
    } else {
        V8DebuggerAgentImpl::remove_breakpoint_for(V8InspectorSessionImpl::debugger_agent(session), function, source);
    }
}

impl V8Console {
    pub unsafe fn debug_function_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut function = Local::<Function>::new();
        let mut condition = Local::<String>::new();
        if !MaybeLocal::<Function>::to_local(&ConsoleHelper::first_arg_as_function(&raw mut helper), &raw mut function)
        {
            return;
        }
        if ConsoleCallArguments::length(args) > 1
            && Value::is_string(Local::<Value>::arrow(&ConsoleCallArguments::index(args, 1)))
        {
            condition = ConsoleCallArguments::index(args, 1).as_string();
        }
        set_function_breakpoint(
            &raw mut helper,
            session_id,
            function,
            BreakpointSource::DebugCommandBreakpointSource,
            condition,
            true,
        );
    }

    pub unsafe fn undebug_function_callback(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        session_id: i32,
    ) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(&ConsoleHelper::first_arg_as_function(&raw mut helper), &raw mut function)
        {
            return;
        }
        set_function_breakpoint(
            &raw mut helper,
            session_id,
            function,
            BreakpointSource::DebugCommandBreakpointSource,
            Local::<String>::new(),
            false,
        );
    }

    pub unsafe fn monitor_function_callback(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        session_id: i32,
    ) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(&ConsoleHelper::first_arg_as_function(&raw mut helper), &raw mut function)
        {
            return;
        }
        let mut name = Function::get_name(Local::<Function>::arrow(&raw const function));
        if !Value::is_string(Local::<Value>::arrow(&raw const name))
            || String::length(Local::<String>::arrow(&name.as_string())) == 0
        {
            name = Function::get_inferred_name(Local::<Function>::arrow(&raw const function));
        }
        rt::object!(
            String16,
            function_name = to_protocol_string_with_type_check(FunctionCallbackInfo::<Value>::get_isolate(info), name)
        );
        rt::object!(builder = String16Builder::construct());
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"console.log(\"function ".as_ptr());
            String16Builder::append(builder, t.live());
        }
        if String16::is_empty(function_name) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"(anonymous function)".as_ptr());
                String16Builder::append(builder, t.live());
            }
        } else {
            String16Builder::append(builder, function_name);
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c" called\" + (typeof arguments !== \"undefined\" && arguments.length > 0 ? \" with arguments: \" + Array.prototype.join.call(arguments, \", \") : \"\")) && false".as_ptr());
            String16Builder::append(builder, t.live());
        }
        {
            rt::temp!(t, String16);
            set_function_breakpoint(
                &raw mut helper,
                session_id,
                function,
                BreakpointSource::MonitorCommandBreakpointSource,
                to_v8_string(FunctionCallbackInfo::<Value>::get_isolate(info), {
                    String16Builder::to_string(t.p(), builder);
                    t.live()
                }),
                true,
            );
        }
    }

    pub unsafe fn unmonitor_function_callback(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        session_id: i32,
    ) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let mut function = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(&ConsoleHelper::first_arg_as_function(&raw mut helper), &raw mut function)
        {
            return;
        }
        set_function_breakpoint(
            &raw mut helper,
            session_id,
            function,
            BreakpointSource::MonitorCommandBreakpointSource,
            Local::<String>::new(),
            false,
        );
    }

    pub unsafe fn last_evaluation_result_callback(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        session_id: i32,
    ) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        rt::scoped!(
            shared_ptr<InjectedScript>,
            injected_script = ConsoleHelper::injected_script(&raw mut helper, session_id)
        );
        if !injected_script.to_bool() {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            InjectedScript::last_evaluation_result(injected_script.arrow()),
        );
    }
}

pub unsafe fn inspect_impl(
    info: *const FunctionCallbackInfo<Value>,
    value: Local<Value>,
    session_id: i32,
    request: InspectRequest,
    inspector: *mut V8InspectorImpl,
    omit_focus: bool,
) {
    if matches!(request, InspectRequest::Regular) {
        ReturnValue::<Value>::set_local::<Value>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), value);
    }
    rt::local!(args = ConsoleCallArguments::construct(info));
    rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), inspector));
    rt::scoped!(
        shared_ptr<InjectedScript>,
        injected_script = ConsoleHelper::injected_script(&raw mut helper, session_id)
    );
    if !injected_script.to_bool() {
        return;
    }
    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
    rt::local!(response, DispatchResponse);
    {
        rt::temp!(t, String16);
        rt::temp!(t_3, WrapOptions);
        rt::temp!(t_2, WrapOptions);
        InjectedScript::wrap_object(
            response,
            injected_script.arrow(),
            value,
            {
                String16::construct_from_str(t.p(), rt::EMPTY.as_ptr());
                t.live()
            },
            {
                WrapOptions::construct_move(t_2.p(), {
                    *t_3.p() = WrapOptions {
                        mode: WrapMode::IdOnly,
                        serialization_options: WrapSerializationOptions {
                            max_depth: MAX_INT,
                            additional_parameters: Global::<Object>::new(),
                        },
                    };
                    t_3.live()
                });
                t_2.live()
            },
            &raw mut wrapped_object,
        );
    }
    let _response = rt::guard(response);
    if !DispatchResponse::is_success(response) {
        return;
    }
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, hints = DictionaryValue::create());
    if matches!(request, InspectRequest::CopyToClipboard) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                hints.arrow(),
                {
                    String16::construct_from_str(t.p(), c"copyToClipboard".as_ptr());
                    t.live()
                },
                true,
            );
        }
    } else if matches!(request, InspectRequest::QueryObjects) {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                hints.arrow(),
                {
                    String16::construct_from_str(t.p(), c"queryObjects".as_ptr());
                    t.live()
                },
                true,
            );
        }
    }
    if omit_focus {
        {
            rt::temp!(t, String16);
            DictionaryValue::set_boolean(
                hints.arrow(),
                {
                    String16::construct_from_str(t.p(), c"omitFocus".as_ptr());
                    t.live()
                },
                true,
            );
        }
    }
    let session = ConsoleHelper::session(&raw mut helper, session_id);
    if !session.is_null() {
        V8RuntimeAgentImpl::inspect(
            V8InspectorSessionImpl::runtime_agent(session),
            unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new_move(&raw mut wrapped_object),
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new_move(&raw mut hints),
            ConsoleHelper::context_id(&raw const helper),
        );
    }
}

impl V8Console {
    pub unsafe fn inspect_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            return;
        }
        let mut omit_focus = false;
        if FunctionCallbackInfo::<Value>::length(info) >= 2
            && Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
            let context = Isolate::get_current_context(isolate);
            let options = FunctionCallbackInfo::<Value>::index(info, 1).as_();
            let mut focus_value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const options),
                    context,
                    Local::<Value>::from_local(to_v8_string_internalized_str(isolate, c"focus".as_ptr())),
                ),
                &raw mut focus_value,
            ) {
                return;
            }
            if Value::is_false(Local::<Value>::arrow(&raw const focus_value)) {
                omit_focus = true;
            }
        }
        inspect_impl(
            info,
            FunctionCallbackInfo::<Value>::index(info, 0),
            session_id,
            InspectRequest::Regular,
            (*this).m_inspector,
            omit_focus,
        );
    }

    pub unsafe fn copy_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            return;
        }
        inspect_impl(
            info,
            FunctionCallbackInfo::<Value>::index(info, 0),
            session_id,
            InspectRequest::CopyToClipboard,
            (*this).m_inspector,
            false,
        );
    }

    pub unsafe fn query_objects_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>, session_id: i32) {
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            return;
        }
        let mut arg = FunctionCallbackInfo::<Value>::index(info, 0);
        if Value::is_function(Local::<Value>::arrow(&raw const arg)) {
            let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut prototype = Local::<Value>::new();
            if MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Function>::arrow(&arg.as_function()) as *mut Object,
                    Isolate::get_current_context(isolate),
                    Local::<Value>::from_local(to_v8_string_internalized_str(isolate, c"prototype".as_ptr())),
                ),
                &raw mut prototype,
            ) && Value::is_object(Local::<Value>::arrow(&raw const prototype))
            {
                arg = prototype;
            }
            if TryCatch::has_caught(try_catch) {
                TryCatch::re_throw(try_catch);
                return;
            }
        }
        inspect_impl(info, arg, session_id, InspectRequest::QueryObjects, (*this).m_inspector, false);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn inspected_object(
        this: *mut Self,
        info: *const FunctionCallbackInfo<Value>,
        session_id: i32,
        num: u32,
    ) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, &ConsoleContext::new(), (*this).m_inspector));
        let session = ConsoleHelper::session(&raw mut helper, session_id);
        if !session.is_null() {
            let object = V8InspectorSessionImpl::inspected_object(session, num);
            let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
            if !object.is_null() {
                ReturnValue::<Value>::set_local::<Value>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    V8InspectorSessionInspectable::get(object, Isolate::get_current_context(isolate)),
                );
            } else {
                ReturnValue::<Value>::set_local::<Primitive>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    undefined(isolate),
                );
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_memory_getter(this: *mut Self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::get_current();
        let data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make::<Self>(
            isolate,
            this,
            Self::POINTER_TAG,
        ));
        Object::set_accessor_property(
            Local::<Object>::arrow(&raw const console),
            Local::<Name>::from_local(to_v8_string_internalized_str(isolate, c"memory".as_ptr())),
            MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(Self::call_memory_getter_callback),
                data,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
            )),
            MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(Self::call_memory_setter_callback),
                data,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            )),
            NONE,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_async_stack_tagging_api(this: *mut Self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::get_current();
        let data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make::<Self>(
            isolate,
            this,
            Self::POINTER_TAG,
        ));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        create_bound_function_property(
            context,
            console,
            data,
            c"createTask".as_ptr(),
            Some(Self::call_create_task),
            SideEffectType::HasSideEffect,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_command_line_api(
        this: *mut Self,
        context: Local<Context>,
        mut session_id: i32,
    ) -> Local<Object> {
        let isolate = Isolate::get_current();
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let command_line_api = Object::make(isolate);
        Object::set_prototype(
            Local::<Object>::arrow(&raw const command_line_api),
            context,
            Local::<Value>::from_local_primitive(null(isolate)),
        )
        .from_maybe(&false);
        let console_data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make::<Self>(
            isolate,
            this,
            Self::POINTER_TAG,
        ));
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dir".as_ptr(),
            Some(Self::call_dir),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dirxml".as_ptr(),
            Some(Self::call_dir_xml),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profile".as_ptr(),
            Some(Self::call_profile),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profileEnd".as_ptr(),
            Some(Self::call_profile_end),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"clear".as_ptr(),
            Some(Self::call_clear),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"table".as_ptr(),
            Some(Self::call_table),
            SideEffectType::HasSideEffect,
        );
        let session_data = make_garbage_collected_5::<*mut *mut Self, *mut i32, CommandLineAPIData, *mut Self, *mut i32>(
            CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)),
            &mut { this },
            &raw mut session_id,
        );
        let data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make::<CommandLineAPIData>(
            isolate,
            session_data,
            CommandLineAPIData::POINTER_TAG,
        ));
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"keys".as_ptr(),
            Some(Self::call_keys_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"values".as_ptr(),
            Some(Self::call_values_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"debug".as_ptr(),
            Some(Self::call_debug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"undebug".as_ptr(),
            Some(Self::call_undebug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"monitor".as_ptr(),
            Some(Self::call_monitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"unmonitor".as_ptr(),
            Some(Self::call_unmonitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"inspect".as_ptr(),
            Some(Self::call_inspect_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"copy".as_ptr(),
            Some(Self::call_copy_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"queryObjects".as_ptr(),
            Some(Self::call_query_objects_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$_".as_ptr(),
            Some(Self::call_last_evaluation_result_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$0".as_ptr(),
            Some(Self::call_inspected_object0),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$1".as_ptr(),
            Some(Self::call_inspected_object1),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$2".as_ptr(),
            Some(Self::call_inspected_object2),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$3".as_ptr(),
            Some(Self::call_inspected_object3),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$4".as_ptr(),
            Some(Self::call_inspected_object4),
            SideEffectType::HasNoSideEffect,
        );
        V8InspectorClient::dyn_install_additional_command_line_api(
            V8InspectorImpl::client((*this).m_inspector),
            context,
            command_line_api,
        );
        command_line_api
    }
}

pub unsafe fn is_command_line_api_getter(name: *const String16) -> bool {
    if String16::length(name) != 2 {
        return false;
    }
    // $0 ... $4, $_
    String16::index(name, 0) == b'$' as u16
        && ((String16::index(name, 1) >= b'0' as u16 && String16::index(name, 1) <= b'4' as u16)
            || String16::index(name, 1) == b'_' as u16)
}

impl CommandLineAPIScopeData {
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            visitor,
            &raw const (*this).m_command_line_api,
        );
        Visitor::trace_object::<
            TracedReference<PrimitiveArray>,
            TraceTraitTracedReference<TracedReference<PrimitiveArray>>,
        >(visitor, &raw const (*this).m_installed_methods);
    }
}

impl CommandLineAPIScope {
    pub unsafe fn accessor_getter_callback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = CppHeapExternal::value::<CommandLineAPIScopeData>(
            Local::<CppHeapExternal>::arrow(
                &PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                    .as_cpp_heap_external(),
            ),
            isolate,
            CppHeapPointerTagRange::with_last(
                CommandLineAPIScopeData::POINTER_TAG,
                CommandLineAPIScopeData::POINTER_TAG,
            ),
        );
        check_not_null!(data, c"(data) != nullptr");
        let command_line_api = CommandLineAPIScopeData::command_line_api(data, isolate);
        if command_line_api.base.base.is_empty() {
            use_!(Use::new::<bool>(
                &mut Object::delete(
                    Local::<Object>::arrow(&PropertyCallbackInfo::<Value>::holder(info)),
                    context,
                    Local::<Value>::from_local_name(name)
                )
                .from_maybe(&false)
            ));
            return;
        }
        let mut value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(
                Local::<Object>::arrow(&raw const command_line_api),
                context,
                Local::<Value>::from_local_name(name),
            ),
            &raw mut value,
        ) {
            return;
        }
        if {
            rt::temp!(t, String16);
            to_protocol_string_with_type_check(
                t.p(),
                PropertyCallbackInfo::<Value>::get_isolate(info),
                Local::<Value>::from_local_name(name),
            );
            is_command_line_api_getter(t.live())
        } {
            rt::object!(microtasks = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
            if MaybeLocal::<Value>::to_local(
                &Function::call(
                    Local::<Function>::arrow(&value.as_function()),
                    context,
                    Local::<Value>::from_local_object(command_line_api),
                    0,
                    std::ptr::null_mut::<Local<Value>>(),
                ),
                &raw mut value,
            ) {
                ReturnValue::<Value>::set_local::<Value>(
                    &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                    value,
                );
            }
        } else {
            ReturnValue::<Value>::set_local::<Value>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), value);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn accessor_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter_callback(rt::same_bytes(p0), p1)
    }

    pub unsafe fn accessor_setter_callback(
        name: Local<Name>,
        value: Local<Value>,
        info: *const PropertyCallbackInfo<Boolean>,
    ) {
        let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
        let context = Isolate::get_current_context(isolate);
        let data = CppHeapExternal::value::<CommandLineAPIScopeData>(
            Local::<CppHeapExternal>::arrow(
                &PropertyCallbackInfo::<Boolean>::data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(
                    info,
                )
                .as_cpp_heap_external(),
            ),
            isolate,
            CppHeapPointerTagRange::with_last(
                CommandLineAPIScopeData::POINTER_TAG,
                CommandLineAPIScopeData::POINTER_TAG,
            ),
        );
        check_not_null!(data, c"(data) != nullptr");
        if CommandLineAPIScopeData::command_line_api(data, isolate).base.base.is_empty() {
            return;
        }
        if !Object::delete(
            Local::<Object>::arrow(&PropertyCallbackInfo::<Boolean>::holder(info)),
            context,
            Local::<Value>::from_local_name(name),
        )
        .from_maybe(&false)
        {
            return;
        }
        if !Object::create_data_property(
            Local::<Object>::arrow(&PropertyCallbackInfo::<Boolean>::holder(info)),
            context,
            name,
            value,
        )
        .from_maybe(&false)
        {
            return;
        }
        let methods = CommandLineAPIScopeData::installed_methods(data, isolate);
        let mut i: i32 = 0;
        'outer: while i < PrimitiveArray::length(Local::<PrimitiveArray>::arrow(&raw const methods)) {
            'next: {
                let method_name = PrimitiveArray::get(Local::<PrimitiveArray>::arrow(&raw const methods), isolate, i);
                if !Value::strict_equals(
                    Local::<Name>::arrow(&raw const name) as *const Value,
                    Local::<Value>::from_local_primitive(method_name),
                ) {
                    break 'next;
                }
                PrimitiveArray::set(Local::<PrimitiveArray>::arrow(&raw const methods), isolate, i, undefined(isolate));
                break 'outer;
            }
            i += 1;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn accessor_setter_callback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

pub unsafe fn unsafe_command_line_api_fns() -> *mut SetStringView {
    // "get"-ting these functions from the global proxy is considered a side-effect.
    // Otherwise, malicious sites could stash references to these functions through
    // previews / ValueMirror and use them across origin isolation.
    if UNSAFE_COMMAND_LINE_API_FNS_OBJECT_GUARD.begin() {
        LeakyObject::<SetStringView>::construct_from_string_view(
            UNSAFE_COMMAND_LINE_API_FNS_OBJECT.p(),
            initializer_list::of(&[
                string_view::of(c"debug"),
                string_view::of(c"undebug"),
                string_view::of(c"monitor"),
                string_view::of(c"unmonitor"),
                string_view::of(c"inspect"),
                string_view::of(c"copy"),
                string_view::of(c"queryObjects"),
            ]),
        );
        UNSAFE_COMMAND_LINE_API_FNS_OBJECT_GUARD.end();
    }
    LeakyObject::<SetStringView>::get(UNSAFE_COMMAND_LINE_API_FNS_OBJECT.p())
}

/// "get"-ting these functions from the global proxy is considered a side-effect.
/// Otherwise, malicious sites could stash references to these functions through
/// previews / ValueMirror and use them across origin isolation.
pub static UNSAFE_COMMAND_LINE_API_FNS_OBJECT: rt::Global<LeakyObject<SetStringView>> = rt::Global::zeroed();

pub static UNSAFE_COMMAND_LINE_API_FNS_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn is_unsafe_command_line_api_fn(
    context: Local<Context>,
    command_line_api: Local<Object>,
    name: Local<Name>,
    isolate: *mut Isolate,
) -> bool {
    rt::local!(name_str, string);
    {
        rt::temp!(t, String16);
        to_protocol_string_with_type_check(t.p(), isolate, Local::<Value>::from_local_name(name));
        String16::utf8(name_str, t.live());
    }
    let _name_str = rt::guard(name_str);
    if SetStringView::count_string_view(unsafe_command_line_api_fns(), &string::to_string_view(name_str)) > 0 {
        return true;
    }
    let mut descriptor_val = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &Object::get_own_property_descriptor(Local::<Object>::arrow(&raw const command_line_api), context, name),
        &raw mut descriptor_val,
    ) || !Value::is_object(Local::<Value>::arrow(&raw const descriptor_val))
    {
        return false;
    }
    let descriptor = descriptor_val.as_();
    let mut value = Local::<Value>::new();
    if !MaybeLocal::<Value>::to_local(
        &Object::get(
            Local::<Object>::arrow(&raw const descriptor),
            context,
            Local::<Value>::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                isolate,
                rt::literal(b"value\0"),
                NewStringType::Normal,
            )),
        ),
        &raw mut value,
    ) {
        return false;
    }
    is_api_function_with_side_effects(value)
}

impl CommandLineAPIScope {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        this: *mut Self,
        context: Local<Context>,
        mut command_line_api: Local<Object>,
        global: Local<Object>,
    ) {
        (*this).m_isolate = Isolate::get_current();
        (*this).m_context = Global::<Context>::with_isolate((*this).m_isolate, context);
        (*this).m_global = Global::<Object>::with_isolate((*this).m_isolate, global);
        BasicPersistent::<CommandLineAPIScopeData, StrongPersistentPolicy>::construct_command_line_api_scope_data(
            &raw mut (*this).m_data,
            make_garbage_collected_5::<
                *mut *mut Isolate,
                *mut Local<Object>,
                CommandLineAPIScopeData,
                *mut *mut Isolate,
                *mut Local<Object>,
            >(
                CppHeap::get_allocation_handle(Isolate::get_cpp_heap((*this).m_isolate)),
                &raw mut (*this).m_isolate,
                &raw mut command_line_api,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_409_VALUE.p() }),
        );
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let mut names = Local::<Array>::new();
        if !MaybeLocal::<Array>::to_local(
            &Object::get_own_property_names(Local::<Object>::arrow(&raw const command_line_api), context),
            &raw mut names,
        ) {
            return;
        }
        let installed_methods =
            PrimitiveArray::make((*this).m_isolate, Array::length(Local::<Array>::arrow(&raw const names)) as i32);
        CommandLineAPIScopeData::set_installed_methods(
            BasicPersistent::<CommandLineAPIScopeData, StrongPersistentPolicy>::arrow(&raw const (*this).m_data),
            (*this).m_isolate,
            installed_methods,
        );
        let external_data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make::<CommandLineAPIScopeData>(
                (*this).m_isolate,
                BasicPersistent::<CommandLineAPIScopeData, StrongPersistentPolicy>::get(&raw const (*this).m_data),
                CommandLineAPIScopeData::POINTER_TAG,
            ));
        let mut i: u32 = 0;
        while i < Array::length(Local::<Array>::arrow(&raw const names)) {
            'next: {
                let mut name = Local::<Value>::new();
                if !MaybeLocal::<Value>::to_local(
                    &Object::get_u32(Local::<Array>::arrow(&raw const names) as *mut Object, context, i),
                    &raw mut name,
                ) || !Value::is_name(Local::<Value>::arrow(&raw const name))
                {
                    break 'next;
                }
                if Object::has_real_named_property(Local::<Object>::arrow(&raw const global), context, name.as_name())
                    .from_maybe(&true)
                {
                    break 'next;
                }
                let get_accessor_side_effect_type: SideEffectType =
                    if is_unsafe_command_line_api_fn(context, command_line_api, name.as_name(), Self::isolate(this)) {
                        SideEffectType::HasSideEffect
                    } else {
                        SideEffectType::HasNoSideEffect
                    };
                if !Object::set_native_data_property(
                    Local::<Object>::arrow(&raw const global),
                    context,
                    name.as_name(),
                    Some(Self::accessor_getter_callback_plain),
                    Some(Self::accessor_setter_callback_plain),
                    external_data,
                    DONT_ENUM,
                    get_accessor_side_effect_type,
                    SideEffectType::HasSideEffect,
                )
                .from_maybe(&false)
                {
                    break 'next;
                }
                PrimitiveArray::set(
                    Local::<PrimitiveArray>::arrow(&raw const installed_methods),
                    (*this).m_isolate,
                    i as i32,
                    Local::<Primitive>::from_local_name(name.as_name()),
                );
            }
            i += 1;
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            CommandLineAPIScopeData::clear_command_line_api(BasicPersistent::<
                CommandLineAPIScopeData,
                StrongPersistentPolicy,
            >::arrow(&raw const (*this).m_data));
            if Isolate::is_execution_terminating((*this).m_isolate) {
                break 'body;
            }
            rt::object!(
                microtasks_scope =
                    MicrotasksScope::construct(Self::context(this), MicrotasksScopeType::DoNotRunMicrotasks)
            );
            let names = CommandLineAPIScopeData::installed_methods(
                BasicPersistent::<CommandLineAPIScopeData, StrongPersistentPolicy>::arrow(&raw const (*this).m_data),
                (*this).m_isolate,
            );
            if names.base.base.is_empty() {
                break 'body;
            }
            let mut i: i32 = 0;
            while i < PrimitiveArray::length(Local::<PrimitiveArray>::arrow(&raw const names)) {
                let name = PrimitiveArray::get(Local::<PrimitiveArray>::arrow(&raw const names), (*this).m_isolate, i);
                if Value::is_name(Local::<Primitive>::arrow(&raw const name) as *const Value) {
                    let mut descriptor = Local::<Value>::new();
                    MaybeLocal::<Value>::to_local(
                        &Object::get_own_property_descriptor(
                            Local::<Object>::arrow(&Self::global(this)),
                            Self::context(this),
                            name.as_name(),
                        ),
                        &raw mut descriptor,
                    );
                }
                i += 1;
            }
        }
        BasicPersistent::<CommandLineAPIScopeData, StrongPersistentPolicy>::destroy(&raw mut (*this).m_data);
        Global::<Object>::destroy(&raw mut (*this).m_global);
        Global::<Context>::destroy(&raw mut (*this).m_context);
    }
}

rt::forward!(CommandLineAPIScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_console.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
