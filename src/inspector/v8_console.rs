// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console.cc, src/inspector/v8-console.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::gen_::src::inspector::protocol::Runtime::RemoteObject;
use crate::include::cppgc::allocation::make_garbage_collected_allocation_handle;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_cppgc::TraceTraitTracedReference;
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_inspector::StringView;
use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, LocalVector, MaybeLocal};
use crate::include::v8_microtask_queue::{MicrotasksScope, MicrotasksScopeType};
use crate::include::v8_object::{DONT_ENUM, NONE, Object, ObjectWrappable, ObjectWrapperTypeInfo, SideEffectType};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Name, NewStringType, PrimitiveArray, String, null, undefined};
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::array::to_array;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::lib::set::SetStringView;
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_746_VALUE, source_location};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::opaque::StrongMemberTag;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::check_not_null;
use crate::src::base::macros::{Use, use_2};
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
use crate::src::inspector::v8_debugger::{WrapMode, WrapOptions, WrapSerializationOptions};
use crate::src::inspector::v8_debugger_agent_impl::BreakpointSource;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use crate::src::inspector::v8_value_utils::{create_data_property, create_data_property_array};
use crate::src::sandbox::cppheap_pointer_tag::{
    INSPECTOR_COMMAND_LINE_API_DATA_TAG, INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG, INSPECTOR_V8_CONSOLE_TAG,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::Trace;

/// Console API
/// https://console.spec.whatwg.org/#console-namespace
#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8Console {
    pub base: ConsoleDelegate,
    pub m_inspector: Ptr<V8InspectorImpl>,
    /// We cache the task template for the async stack tagging API for faster
    /// instantiation. Use `taskTemplate()` to retrieve the lazily created
    /// template.
    pub m_task_template: TracedReference<ObjectTemplate>,
}

rt::derives!(V8Console, base: ConsoleDelegate);

impl V8Console {
    #[inline]
    pub unsafe fn destroy(&self) { ConsoleDelegate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommandLineAPIScope {
    pub m_isolate: Ptr<Isolate>,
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
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, command_line_api: Local<Object>) {
        self.m_command_line_api.construct_with_isolate(isolate, command_line_api);
        self.m().m_installed_methods = TracedReference::<PrimitiveArray>::new();
    }

    #[inline]
    pub unsafe fn command_line_api(&self, isolate: Ptr<Isolate>) -> Local<Object> {
        self.m_command_line_api.get(isolate)
    }

    #[inline]
    pub unsafe fn clear_command_line_api(&self) { TracedReferenceBase::reset(&self.m_command_line_api); }

    #[inline]
    pub unsafe fn installed_methods(&self, isolate: Ptr<Isolate>) -> Local<PrimitiveArray> {
        self.m_installed_methods.get(isolate)
    }

    #[inline]
    pub unsafe fn set_installed_methods(&self, isolate: Ptr<Isolate>, installed_methods: Local<PrimitiveArray>) {
        self.m_installed_methods.reset(isolate, installed_methods.p());
    }
}

impl CommandLineAPIScope {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.m_isolate }

    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.m_context.get(self.isolate()) }

    #[inline]
    pub unsafe fn global(&self) -> Local<Object> { self.m_global.get(self.isolate()) }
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
    pub unsafe fn construct(&self, console: Ptr<V8Console>, session_id: i32) {
        self.m_console.construct(console);
        self.m().m_session_id = session_id;
    }

    #[inline]
    pub unsafe fn console(&self) -> Ptr<V8Console> { self.m_console.get() }

    #[inline]
    pub unsafe fn session_id(&self) -> i32 { self.m_session_id }
}

impl V8Console {
    pub const POINTER_TAG: CppHeapPointerTag = INSPECTOR_V8_CONSOLE_TAG;

    #[inline]
    pub unsafe fn clear_inspector(&self) {
        self.m().m_inspector = Ptr::null();
        TracedReferenceBase::reset(&self.m_task_template);
    }

    #[inline]
    pub unsafe fn call_create_task(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.create_task(info);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_create_task(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_create_task(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_memory_getter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.memory_getter_callback(info);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_memory_getter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_getter_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_memory_setter_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.memory_setter_callback(info);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_memory_setter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_setter_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_copy_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.copy_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_copy_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_copy_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_debug_function_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.debug_function_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_debug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_debug_function_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspect_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspect_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspect_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspect_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspected_object0(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspected_object0(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspected_object0(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object0(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspected_object1(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspected_object1(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspected_object1(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object1(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspected_object2(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspected_object2(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspected_object2(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object2(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspected_object3(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspected_object3(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspected_object3(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object3(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_inspected_object4(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.inspected_object4(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_inspected_object4(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object4(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_keys_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.keys_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_keys_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_keys_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_last_evaluation_result_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.last_evaluation_result_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_last_evaluation_result_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_last_evaluation_result_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_monitor_function_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.monitor_function_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_monitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_monitor_function_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_query_objects_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.query_objects_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_query_objects_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_query_objects_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_undebug_function_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.undebug_function_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_undebug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_undebug_function_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_unmonitor_function_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.unmonitor_function_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_unmonitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_unmonitor_function_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_values_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let data = info.data_v2().as_cpp_heap_external().value::<CommandLineAPIData>(
            info.get_isolate(),
            CppHeapPointerTagRange::with_last(CommandLineAPIData::POINTER_TAG, CommandLineAPIData::POINTER_TAG),
        );
        check_not_null!(data, c"(data) != nullptr");
        let console = data.console();
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        console.values_callback(info, data.session_id());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_values_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_values_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_clear(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.clear(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_clear(p0: *const FunctionCallbackInfo<Value>) { Self::call_clear(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn call_dir(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.dir(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_dir(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn call_dir_xml(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.dir_xml(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_dir_xml(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir_xml(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn call_profile(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.profile(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_profile(p0: *const FunctionCallbackInfo<Value>) { Self::call_profile(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn call_profile_end(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.profile_end(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_profile_end(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_profile_end(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_table(info: Ptr<FunctionCallbackInfo<Value>>) {
        let console = info
            .data_v2()
            .as_cpp_heap_external()
            .value::<Self>(info.get_isolate(), CppHeapPointerTagRange::with_last(Self::POINTER_TAG, Self::POINTER_TAG));
        check_not_null!(console, c"(console) != nullptr");
        check_not_null!(console.m_inspector, c"(console->m_inspector) != nullptr");
        rt::local!(args = ConsoleCallArguments::construct(info));
        console.table(args, Ptr::to(&mut ConsoleContext::new()));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn call_plain_table(p0: *const FunctionCallbackInfo<Value>) { Self::call_table(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn inspected_object0(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        self.inspected_object(info, session_id, 0);
    }

    #[inline]
    pub unsafe fn inspected_object1(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        self.inspected_object(info, session_id, 1);
    }

    #[inline]
    pub unsafe fn inspected_object2(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        self.inspected_object(info, session_id, 2);
    }

    #[inline]
    pub unsafe fn inspected_object3(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        self.inspected_object(info, session_id, 3);
    }

    #[inline]
    pub unsafe fn inspected_object4(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        self.inspected_object(info, session_id, 4);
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
    type_info: ptr::null(),
    slots: V8ConsoleVtable {
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        debug: |p0, p1, p2| unsafe { (*p0).debug(Ptr::new(p1), Ptr::new(p2)) },
        error: |p0, p1, p2| unsafe { (*p0).error(Ptr::new(p1), Ptr::new(p2)) },
        info: |p0, p1, p2| unsafe { (*p0).info(Ptr::new(p1), Ptr::new(p2)) },
        log: |p0, p1, p2| unsafe { (*p0).log(Ptr::new(p1), Ptr::new(p2)) },
        warn: |p0, p1, p2| unsafe { (*p0).warn(Ptr::new(p1), Ptr::new(p2)) },
        dir: |p0, p1, p2| unsafe { (*p0).dir(Ptr::new(p1), Ptr::new(p2)) },
        dir_xml: |p0, p1, p2| unsafe { (*p0).dir_xml(Ptr::new(p1), Ptr::new(p2)) },
        table: |p0, p1, p2| unsafe { (*p0).table(Ptr::new(p1), Ptr::new(p2)) },
        trace_2: |p0, p1, p2| unsafe { (*p0).trace_console_call_arguments(Ptr::new(p1), Ptr::new(p2)) },
        group: |p0, p1, p2| unsafe { (*p0).group(Ptr::new(p1), Ptr::new(p2)) },
        group_collapsed: |p0, p1, p2| unsafe { (*p0).group_collapsed(Ptr::new(p1), Ptr::new(p2)) },
        group_end: |p0, p1, p2| unsafe { (*p0).group_end(Ptr::new(p1), Ptr::new(p2)) },
        clear: |p0, p1, p2| unsafe { (*p0).clear(Ptr::new(p1), Ptr::new(p2)) },
        count: |p0, p1, p2| unsafe { (*p0).count(Ptr::new(p1), Ptr::new(p2)) },
        count_reset: |p0, p1, p2| unsafe { (*p0).count_reset(Ptr::new(p1), Ptr::new(p2)) },
        assert_: |p0, p1, p2| unsafe { (*p0).assert(Ptr::new(p1), Ptr::new(p2)) },
        profile: |p0, p1, p2| unsafe { (*p0).profile(Ptr::new(p1), Ptr::new(p2)) },
        profile_end: |p0, p1, p2| unsafe { (*p0).profile_end(Ptr::new(p1), Ptr::new(p2)) },
        time: |p0, p1, p2| unsafe { (*p0).time(Ptr::new(p1), Ptr::new(p2)) },
        time_log: |p0, p1, p2| unsafe { (*p0).time_log(Ptr::new(p1), Ptr::new(p2)) },
        time_end: |p0, p1, p2| unsafe { (*p0).time_end(Ptr::new(p1), Ptr::new(p2)) },
        time_stamp: |p0, p1, p2| unsafe { (*p0).time_stamp(Ptr::new(p1), Ptr::new(p2)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<V8Console>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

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
    pub m_isolate: Ptr<Isolate>,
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

rt::derives!(TaskInfo, base: ObjectWrappable);

impl TaskInfo {
    /// For these task IDs we duplicate the ID logic from blink and use even
    /// pointers compared to the odd IDs we use for promises. This guarantees that
    /// we don't have any conflicts between task IDs.
    #[inline]
    pub unsafe fn id(&self) -> Ptr<rt::c_void> { Ptr::new(((self.m_id.get().raw() as usize) << 1) as *mut rt::c_void) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn run_task_plain(p0: *const FunctionCallbackInfo<Value>) { Self::run_task(Ptr::new(p0)) }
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
    type_info: ptr::null(),
    slots: TaskInfoVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe {
            Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw() as *const i8
        },
        get_wrapper_type_info: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
            p_.raw() as *const ObjectWrapperTypeInfo
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

pub unsafe fn console_context_to_string(
    ret: Ptr<String16>,
    isolate: Ptr<Isolate>,
    console_context: Ptr<ConsoleContext>,
) {
    if console_context.id() == 0 {
        *ret.m() = String16::new();
        return;
    }
    rt::object!(String16, t = to_protocol_string(isolate, console_context.name()));
    rt::temp!(t_2, String16);
    rt::object!(
        String16,
        t_3 = (*t).add({
            t_2.p().construct_from_str(c"#".p());
            t_2.live()
        })
    );
    rt::temp!(t_4, String16);
    (*t_3).add(ret, {
        String16::from_integer(t_4.p(), console_context.id());
        t_4.live()
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleHelper {
    pub m_info: Ptr<ConsoleCallArguments>,
    pub m_console_context: Ptr<ConsoleContext>,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_inspected_context: shared_ptr<InspectedContext>,
}

impl ConsoleHelper {
    #[inline]
    pub unsafe fn destroy(&self) { self.m_inspected_context.destroy(); }

    #[inline]
    pub unsafe fn new(
        info: Ptr<ConsoleCallArguments>,
        console_context: Ptr<ConsoleContext>,
        inspector: Ptr<V8InspectorImpl>,
    ) -> Self {
        Self {
            m_info: info,
            m_console_context: console_context,
            m_inspector: inspector,
            m_inspected_context: shared_ptr::new(),
        }
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.m_inspector.isolate() }

    #[inline]
    pub unsafe fn context(&self) -> Local<Context> { self.isolate().get_current_context() }

    #[inline]
    pub unsafe fn context_id(&self) -> i32 { InspectedContext::context_id_with_context(self.context()) }

    #[inline]
    pub unsafe fn group_id(&self) -> i32 { self.m_inspector.context_group_id_i32(self.context_id()) }

    #[inline]
    pub unsafe fn injected_script(&self, session_id: i32) -> shared_ptr<InjectedScript> {
        self.m_inspected_context.assign_move(Ptr::to(
            &mut rt::scoped(self.m_inspector.get_context_with_context_id(self.group_id(), self.context_id())).0,
        ));
        if !self.m_inspected_context.to_bool() {
            return shared_ptr::from_ptrrtcvoid(Ptr::null());
        }
        self.m_inspected_context.get_injected_script(session_id)
    }

    #[inline]
    pub unsafe fn session(&self, session_id: i32) -> Ptr<V8InspectorSessionImpl> {
        self.m_inspector.session_by_id(self.group_id(), session_id)
    }

    /// Returns the console message storage for the current context group, or
    /// nullptr if the current context is not (or no longer) associated with any
    /// context group. The latter can happen for example when user JavaScript
    /// (i.e. a `toString()` method on a label argument) causes the embedder to
    /// destroy the current context. In that case we must not create a storage
    /// for the (invalid) context group 0, since that would never be cleaned up.
    #[inline]
    pub unsafe fn console_message_storage(&self) -> Ptr<V8ConsoleMessageStorage> {
        let context_group_id = self.group_id();
        if context_group_id == 0 {
            return Ptr::null();
        }
        self.m_inspector.ensure_console_message_storage(context_group_id)
    }

    #[inline]
    pub unsafe fn report_call(&self, type_: ConsoleAPIType) {
        if self.m_info.length() == 0 {
            return;
        }
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(self.isolate()));
        arguments.reserve(self.m_info.length() as usize);
        let mut i: i32 = 0;
        while i < self.m_info.length() {
            arguments.push_back(self.m_info.index(i));
            i += 1;
        }
        self.report_call_with_arguments(type_, span::<Local<Value>>::from_value_value(arguments.p()));
    }

    #[inline]
    pub unsafe fn report_call_with_default_argument(&self, type_: ConsoleAPIType, message: Ptr<String16>) {
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(self.isolate()));
        arguments.reserve(self.m_info.length() as usize);
        let mut i: i32 = 0;
        while i < self.m_info.length() {
            arguments.push_back(self.m_info.index(i));
            i += 1;
        }
        if self.m_info.length() == 0 {
            arguments.push_back(Local::<Value>::from_local(to_v8_string(self.isolate(), message)));
        }
        self.report_call_with_arguments(type_, span::<Local<Value>>::from_value_value(arguments.p()));
    }

    #[inline]
    pub unsafe fn report_call_and_replace_first_argument(&self, type_: ConsoleAPIType, message: Ptr<String16>) {
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(self.isolate()));
        arguments.push_back(Local::<Value>::from_local(to_v8_string(self.isolate(), message)));
        let mut i: i32 = 1;
        while i < self.m_info.length() {
            arguments.push_back(self.m_info.index(i));
            i += 1;
        }
        self.report_call_with_arguments(type_, span::<Local<Value>>::from_value_value(arguments.p()));
    }

    #[inline]
    pub unsafe fn report_call_with_argument(&self, type_: ConsoleAPIType, message: Ptr<String16>) {
        let mut arguments =
            to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local(to_v8_string(self.isolate(), message))]));
        self.report_call_with_arguments(type_, span::from_array_mut(arguments.p()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn report_call_with_arguments(&self, type_: ConsoleAPIType, arguments: span<Local<Value>>) {
        if self.group_id() == 0 {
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
                stack_trace.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(self.m_inspector.debugger().capture_stack_trace(true)).0,
                ));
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
                stack_trace.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(V8StackTraceImpl::capture(self.m_inspector.debugger(), 1)).0,
                ));
            }
            _ => {
                // All other APIs get a full stack trace only when the debugger is
                // attached, otherwise record only the top frame.
                stack_trace.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(self.m_inspector.debugger().capture_stack_trace(false)).0,
                ));
            }
        }
        rt::scoped!(unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>, message = {
            rt::temp!(t, String16);
            V8ConsoleMessage::create_for_console_api(self.context(), self.context_id(), self.group_id(), self.m_inspector, self.m_inspector.client().dyn_current_time_ms(), type_, arguments, {
                console_context_to_string(t.p(), self.isolate(), self.m_console_context);
                t.live()
            }, unique_ptr::new_move(stack_trace.p()))
        });
        if self.group_id() == 0 {
            return;
        }
        self.console_message_storage().add_message(unique_ptr::new_move(message.p()));
    }

    /// Returns the first argument converted to a string, or "default" if the
    /// first argument is missing or undefined. Returns an empty MaybeLocal if
    /// the conversion throws an exception or terminates execution.
    #[inline]
    pub unsafe fn first_arg_to_string(&self) -> MaybeLocal<String> {
        if self.m_info.length() > 0 {
            let arg = self.m_info.index(0);
            if arg.is_string() {
                return MaybeLocal::from_local(arg.as_string());
            }
            if !arg.is_undefined() {
                return arg.to_string(self.context());
            }
        }
        MaybeLocal::from_local(to_v8_string_internalized_str(self.isolate(), c"default".p()))
    }

    #[inline]
    pub unsafe fn first_arg_as_object(&self) -> MaybeLocal<Object> {
        if self.m_info.length() < 1 || !self.m_info.index(0).is_object() {
            return MaybeLocal::new();
        }
        MaybeLocal::from_local(self.m_info.index(0).as_())
    }

    #[inline]
    pub unsafe fn first_arg_as_function(&self) -> MaybeLocal<Function> {
        if self.m_info.length() < 1 || !self.m_info.index(0).is_function() {
            return MaybeLocal::new();
        }
        let mut func = self.m_info.index(0).as_function();
        while func.get_bound_function().is_function() {
            func = func.get_bound_function().as_function();
        }
        MaybeLocal::from_local(func)
    }

    #[inline]
    pub unsafe fn for_each_session(
        &self,
        callback: Ptr<function<*const __policy_storage, *mut V8InspectorSessionImpl>>,
    ) {
        self.m_inspector.for_each_session(self.group_id(), callback);
    }
}

impl rt::Destroy for ConsoleHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConsoleHelper) { ConsoleHelper::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn create_bound_function_property(
    context: Local<Context>,
    console: Local<Object>,
    data: Local<Data>,
    name: Ptr<i8>,
    callback: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    side_effect_type: SideEffectType,
) {
    let func_name = to_v8_string_internalized_str(Isolate::get_current(), name);
    let mut func = Local::<Function>::new();
    if !Function::make(context, callback, data, 0, ConstructorBehavior::Throw, side_effect_type).to_local(func.p()) {
        return;
    }
    func.set_name(func_name);
    create_data_property(context, console, Local::from_local(func_name), Local::from_local_function(func));
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InspectRequest {
    Regular,
    CopyToClipboard,
    QueryObjects,
}

impl V8Console {
    pub unsafe fn construct(&self, inspector: Ptr<V8InspectorImpl>) {
        *self.p().cast::<ConsoleDelegate>().m() = ConsoleDelegate::new();
        self.m().vptr = Ptr::new(rt::table!(V8_CONSOLE_VTABLE));
        self.m().m_inspector = inspector;
        self.m().m_task_template = TracedReference::<ObjectTemplate>::new();
    }

    pub unsafe fn debug(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Debug);
    }

    pub unsafe fn error(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Error);
    }

    pub unsafe fn info(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Info);
    }

    pub unsafe fn log(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Log);
    }

    pub unsafe fn warn(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Warning);
    }

    pub unsafe fn dir(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Dir);
    }

    pub unsafe fn dir_xml(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::DirXML);
    }

    pub unsafe fn table(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        Ptr::to(&mut rt::scoped(ConsoleHelper::new(info, console_context, self.m_inspector)).0)
            .report_call(ConsoleAPIType::Table);
    }

    pub unsafe fn trace_console_call_arguments(
        &self,
        info: Ptr<ConsoleCallArguments>,
        console_context: Ptr<ConsoleContext>,
    ) {
        rt::scoped!(ConsoleHelper, t = ConsoleHelper::new(info, console_context, self.m_inspector));
        rt::temp!(t_2, String16);
        t.report_call_with_default_argument(ConsoleAPIType::Trace, {
            t_2.p().construct_from_str(c"console.trace".p());
            t_2.live()
        });
    }

    pub unsafe fn group(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, t = ConsoleHelper::new(info, console_context, self.m_inspector));
        rt::temp!(t_2, String16);
        t.report_call_with_default_argument(ConsoleAPIType::StartGroup, {
            t_2.p().construct_from_str(c"console.group".p());
            t_2.live()
        });
    }

    pub unsafe fn group_collapsed(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, t = ConsoleHelper::new(info, console_context, self.m_inspector));
        rt::temp!(t_2, String16);
        t.report_call_with_default_argument(ConsoleAPIType::StartGroupCollapsed, {
            t_2.p().construct_from_str(c"console.groupCollapsed".p());
            t_2.live()
        });
    }

    pub unsafe fn group_end(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, t = ConsoleHelper::new(info, console_context, self.m_inspector));
        rt::temp!(t_2, String16);
        t.report_call_with_default_argument(ConsoleAPIType::EndGroup, {
            t_2.p().construct_from_str(c"console.groupEnd".p());
            t_2.live()
        });
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn clear(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        if helper.group_id() == 0 {
            return;
        }
        self.m_inspector.client().dyn_console_clear(helper.group_id());
        rt::object!(t = String16::construct_from_str(c"console.clear".p()));
        helper.report_call_with_default_argument(ConsoleAPIType::Clear, t);
    }

    pub unsafe fn count(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut v8_label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(v8_label.p()) {
            return;
        }
        rt::object!(String16, label = to_protocol_string(self.m_inspector.isolate(), v8_label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let mut count: i32 = 0;
        let storage = helper.console_message_storage();
        if !storage.is_null() {
            count = storage.count(helper.context_id(), console_context.id(), label);
            rt::object!(t = String16::construct_from_str(c": ".p()));
            rt::object!(String16, t_2 = (*label).add(t));
            rt::temp!(t_3, String16);
            rt::object!(
                String16,
                t_4 = (*t_2).add({
                    String16::from_integer(t_3.p(), count);
                    t_3.live()
                })
            );
            helper.report_call_with_argument(ConsoleAPIType::Count, t_4);
        }
    }

    pub unsafe fn count_reset(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut v8_label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(v8_label.p()) {
            return;
        }
        rt::object!(String16, label = to_protocol_string(self.m_inspector.isolate(), v8_label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = helper.console_message_storage();
        if !storage.is_null() && !storage.count_reset(helper.context_id(), console_context.id(), label) {
            rt::object!(String16, t = add(c"Count for '".p(), label));
            rt::temp!(t_2, String16);
            rt::object!(
                String16,
                t_3 = (*t).add({
                    t_2.p().construct_from_str(c"' does not exist".p());
                    t_2.live()
                })
            );
            helper.report_call_with_argument(ConsoleAPIType::Warning, t_3);
        }
    }

    pub unsafe fn assert(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        // DCHECK(!helper.firstArgToBoolean(false));
        let isolate = self.m_inspector.isolate();
        rt::scoped!(LocalVector<Value>, arguments = LocalVector::<Value>::new(isolate));
        let mut i: i32 = 1;
        while i < info.length() {
            arguments.push_back(info.index(i));
            i += 1;
        }
        if info.length() < 2 {
            rt::object!(t = String16::construct_from_str(c"console.assert".p()));
            arguments.push_back(Local::<Value>::from_local(to_v8_string(isolate, t)));
        }
        helper
            .report_call_with_arguments(ConsoleAPIType::Assert, span::<Local<Value>>::from_value_value(arguments.p()));
        if helper.group_id() == 0 || isolate.is_execution_terminating() {
            return;
        }
        self.m_inspector.debugger().break_program_on_assert(helper.group_id());
    }

    pub unsafe fn profile(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut v8_title = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(v8_title.p()) {
            return;
        }
        rt::object!(String16, title = to_protocol_string(self.m_inspector.isolate(), v8_title));
        helper.for_each_session(Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                move |session: Ptr<V8InspectorSessionImpl>| {
                    if !session.profiler_agent().is_null() {
                        session.profiler_agent().console_profile(title);
                    }
                }
            ))
            .0,
        ));
    }

    pub unsafe fn profile_end(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut v8_title = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(v8_title.p()) {
            return;
        }
        rt::object!(String16, title = to_protocol_string(self.m_inspector.isolate(), v8_title));
        helper.for_each_session(Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                move |session: Ptr<V8InspectorSessionImpl>| {
                    if !session.profiler_agent().is_null() {
                        session.profiler_agent().console_profile_end(title);
                    }
                }
            ))
            .0,
        ));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(label.p()) {
            return;
        }
        rt::object!(String16, protocol_label = to_protocol_string(self.m_inspector.isolate(), label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = helper.console_message_storage();
        if storage.is_null() {
            return;
        }
        if !storage.time(helper.context_id(), console_context.id(), protocol_label) {
            {
                rt::object!(String16, t = add(c"Timer '".p(), protocol_label));
                rt::temp!(t_2, String16);
                rt::object!(
                    String16,
                    t_3 = (*t).add({
                        t_2.p().construct_from_str(c"' already exists".p());
                        t_2.live()
                    })
                );
                helper.report_call_with_argument(ConsoleAPIType::Warning, t_3);
            }
            return;
        }
        self.m_inspector.client().dyn_console_time(self.m_inspector.isolate(), label);
    }

    pub unsafe fn time_log(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(label.p()) {
            return;
        }
        rt::object!(String16, protocol_label = to_protocol_string(self.m_inspector.isolate(), label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = helper.console_message_storage();
        if storage.is_null() {
            return;
        }
        let elapsed = storage.time_log(helper.context_id(), console_context.id(), protocol_label);
        if !elapsed.has_value() {
            {
                rt::object!(String16, t = add(c"Timer '".p(), protocol_label));
                rt::temp!(t_2, String16);
                rt::object!(
                    String16,
                    t_3 = (*t).add({
                        t_2.p().construct_from_str(c"' does not exist".p());
                        t_2.live()
                    })
                );
                helper.report_call_with_argument(ConsoleAPIType::Warning, t_3);
            }
            return;
        }
        let mut message = rt::room!(String16);
        {
            rt::object!(t = String16::construct_from_str(c": ".p()));
            rt::object!(String16, t_2 = (*protocol_label).add(t));
            rt::temp!(t_3, String16);
            rt::object!(
                String16,
                t_4 = (*t_2).add({
                    String16::from_double(t_3.p(), *elapsed.value_mut());
                    t_3.live()
                })
            );
            rt::temp!(t_5, String16);
            (*t_4).add(message.p(), {
                t_5.p().construct_from_str(c" ms".p());
                t_5.live()
            });
        }
        let _message = rt::guard(message.p());
        helper.report_call_and_replace_first_argument(ConsoleAPIType::Log, message.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_end(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(label.p()) {
            return;
        }
        rt::object!(String16, protocol_label = to_protocol_string(self.m_inspector.isolate(), label));
        // Converting the label to a string above can run arbitrary JavaScript,
        // which might destroy the current context.
        let storage = helper.console_message_storage();
        if storage.is_null() {
            return;
        }
        let elapsed = storage.time_end(helper.context_id(), console_context.id(), protocol_label);
        if !elapsed.has_value() {
            {
                rt::object!(String16, t = add(c"Timer '".p(), protocol_label));
                rt::temp!(t_2, String16);
                rt::object!(
                    String16,
                    t_3 = (*t).add({
                        t_2.p().construct_from_str(c"' does not exist".p());
                        t_2.live()
                    })
                );
                helper.report_call_with_argument(ConsoleAPIType::Warning, t_3);
            }
            return;
        }
        self.m_inspector.client().dyn_console_time_end(self.m_inspector.isolate(), label);
        let mut message = rt::room!(String16);
        {
            rt::object!(t = String16::construct_from_str(c": ".p()));
            rt::object!(String16, t_2 = (*protocol_label).add(t));
            rt::temp!(t_3, String16);
            rt::object!(
                String16,
                t_4 = (*t_2).add({
                    String16::from_double(t_3.p(), *elapsed.value_mut());
                    t_3.live()
                })
            );
            rt::temp!(t_5, String16);
            (*t_4).add(message.p(), {
                t_5.p().construct_from_str(c" ms".p());
                t_5.live()
            });
        }
        let _message = rt::guard(message.p());
        helper.report_call_with_argument(ConsoleAPIType::TimeEnd, message.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_stamp(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        let mut label = Local::<String>::new();
        if !helper.first_arg_to_string().to_local(label.p()) {
            return;
        }
        let isolate = self.m_inspector.isolate();
        rt::scoped!(LocalVector<Value>, args = LocalVector::<Value>::new(isolate));
        args.reserve(info.length() as usize);
        let mut i: i32 = 0;
        while i < info.length() {
            args.push_back(info.index(i));
            i += 1;
        }
        self.m_inspector.client().dyn_console_time_stamp_with_args(isolate, label, args.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// TODO(foolip): There is no spec for the Memory Info API, see blink-dev:
    /// https://groups.google.com/a/chromium.org/d/msg/blink-dev/g5YRCGpC9vs/b4OJz71NmPwJ
    pub unsafe fn memory_getter_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        let mut memory_value = Local::<Value>::new();
        if !self
            .m_inspector
            .client()
            .dyn_memory_info(info.get_isolate(), info.get_isolate().get_current_context())
            .to_local(memory_value.p())
        {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(memory_value);
    }

    pub unsafe fn memory_setter_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        // We can't make the attribute readonly as it breaks existing code that relies
        // on being able to assign to console.memory in strict mode. Instead, the
        // setter just ignores the passed value.  http://crbug.com/468611
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_task(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        let mut isolate = info.get_isolate();
        record_async_stack_tagging_create_task_call(isolate);
        if info.length() < 1 || !info.index(0).is_string() || info.index(0).as_string().length() == 0 {
            isolate.throw_error::<43, 43>(Ptr::new(rt::literal(b"First argument must be a non-empty string.\0")));
            return;
        }
        let task = Ptr::to(&mut self.task_template().new_instance(isolate.get_current_context())).to_local_checked();
        let task_info = make_garbage_collected_allocation_handle::<TaskInfo, _, _, _, _>(
            isolate.get_cpp_heap().get_allocation_handle(),
            isolate.p(),
            Ptr::to(&mut { self.p() }),
        );
        let task_id = task_info.id();
        Object::wrap::<28417>(isolate, task.p(), task_info.cast());
        rt::object!(String16, name_argument = to_protocol_string(isolate, info.index(0).as_string()));
        let task_name = StringView::with_characters_u16(name_argument.characters16(), name_argument.length());
        self.m_inspector.async_task_scheduled(task_name, task_id, /* recurring */ true);
        Ptr::to(&mut info.get_return_value()).set_local(task);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Lazily creates m_taskTemplate and returns a local handle to it.
    /// We can't create the template upfront as to not be part of Chromium's
    /// context snapshot.
    pub unsafe fn task_template(&self) -> Local<ObjectTemplate> {
        let isolate = self.m_inspector.isolate();
        if !self.m_task_template.is_empty() {
            return self.m_task_template.get(isolate);
        }
        let cons_template = FunctionTemplate::make(
            isolate,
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
        let task_template = cons_template.instance_template();
        let signature = Signature::make(isolate, cons_template);
        let func_template = FunctionTemplate::make(
            isolate,
            Some(TaskInfo::run_task_plain),
            Local::<Data>::from_local_value(Local::new()),
            signature,
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        task_template.set_isolate(
            isolate,
            c"run".p(),
            Local::<Data>::from_local_function_template(func_template),
            NONE,
        );
        self.m_task_template.reset(isolate, task_template.p());
        task_template
    }
}

impl TaskInfo {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, console: Ptr<V8Console>) {
        *self.p().cast::<ObjectWrappable>().m() = ObjectWrappable::new();
        self.m().vptr = Ptr::new(rt::table!(TASK_INFO_VTABLE));
        self.m().m_isolate = isolate;
        self.m_console.construct(console);
        self.m().m_id = unique_ptr::<i8, default_delete<i8>>::with_ptr(rt::new_at(
            rt::operator_new(size_of::<i8>()).cast::<i8>(),
            0i8,
        ));
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<TaskInfoVtable>>()).destroy)(self.p().raw()) }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TASK_INFO_VTABLE));
        let inspector = get_inspector(self.m_isolate).cast::<V8InspectorImpl>();
        if !inspector.is_null() {
            inspector.async_task_canceled(self.id());
        }
        self.m_id.destroy_2();
        ObjectWrappable::destroy(self);
    }

    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.m_console.p()); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TaskInfo as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[cfg(not(feature = "libv8.so"))]
impl TaskInfo {
    pub unsafe fn run_task(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() < 1 || !info.index(0).is_function() {
            isolate.throw_error::<35, 35>(Ptr::new(rt::literal(b"First argument must be a function.\0")));
            return;
        }
        let function = info.index(0).as_function();
        let task = info.this_();
        let task_info = Object::unwrap_2::<28417, Self>(isolate, task.p());
        if task_info.is_null() {
            isolate.throw_error::<36, 36>(Ptr::new(rt::literal(b"'run' called with illegal receiver.\0")));
            return;
        }
        let console = task_info.m_console.get();
        check_not_null!(console, c"(console) != nullptr");
        if console.m_inspector.is_null() {
            // Inspector has been cleared, so we're in shutdown.
            return;
        }
        console.m_inspector.async_task_started(task_info.id());
        let mut result = Local::<Value>::new();
        if function
            .call(isolate.get_current_context(), Local::from_local_primitive(undefined(isolate)), 0, Ptr::null())
            .to_local(result.p())
        {
            Ptr::to(&mut info.get_return_value()).set_local(result);
        }
        console.m_inspector.async_task_finished(task_info.id());
    }
}

impl CommandLineAPIData {
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.m_console.p()); }
}

impl V8Console {
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<ObjectTemplate>>>(self.m_task_template.p());
    }

    /// CommandLineAPI
    pub unsafe fn keys_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        let isolate = info.get_isolate();
        Ptr::to(&mut info.get_return_value()).set_local(Array::make(isolate, 0));
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut obj = Local::<Object>::new();
        if !helper.first_arg_as_object().to_local(obj.p()) {
            return;
        }
        let mut names = Local::<Array>::new();
        if !obj.get_own_property_names(isolate.get_current_context()).to_local(names.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(names);
    }

    pub unsafe fn values_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        let isolate = info.get_isolate();
        Ptr::to(&mut info.get_return_value()).set_local(Array::make(isolate, 0));
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut obj = Local::<Object>::new();
        if !helper.first_arg_as_object().to_local(obj.p()) {
            return;
        }
        let mut names = Local::<Array>::new();
        let context = isolate.get_current_context();
        if !obj.get_own_property_names(context).to_local(names.p()) {
            return;
        }
        let values = Array::make(isolate, names.length() as i32);
        let mut i: u32 = 0;
        while i < names.length() {
            let mut key = Local::<Value>::new();
            if !names.get_u32(context, i).to_local(key.p()) {
                return;
            }
            let mut value = Local::<Value>::new();
            if !obj.get(context, key).to_local(value.p()) {
                return;
            }
            if create_data_property_array(context, values, i as i32, value).is_nothing() {
                return;
            }
            i += 1;
        }
        Ptr::to(&mut info.get_return_value()).set_local(values);
    }
}

pub unsafe fn set_function_breakpoint(
    helper: Ptr<ConsoleHelper>,
    session_id: i32,
    function: Local<Function>,
    source: BreakpointSource,
    condition: Local<String>,
    enable: bool,
) {
    let session = helper.session(session_id);
    if session.is_null() {
        return;
    }
    if !session.debugger_agent().enabled() {
        return;
    }
    if enable {
        session.debugger_agent().set_breakpoint_for(function, condition, source);
    } else {
        session.debugger_agent().remove_breakpoint_for(function, source);
    }
}

impl V8Console {
    pub unsafe fn debug_function_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut function = Local::<Function>::new();
        let mut condition = Local::<String>::new();
        if !helper.first_arg_as_function().to_local(function.p()) {
            return;
        }
        if args.length() > 1 && args.index(1).is_string() {
            condition = args.index(1).as_string();
        }
        set_function_breakpoint(
            helper.p(),
            session_id,
            function,
            BreakpointSource::DebugCommandBreakpointSource,
            condition,
            true,
        );
    }

    pub unsafe fn undebug_function_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut function = Local::<Function>::new();
        if !helper.first_arg_as_function().to_local(function.p()) {
            return;
        }
        set_function_breakpoint(
            helper.p(),
            session_id,
            function,
            BreakpointSource::DebugCommandBreakpointSource,
            Local::new(),
            false,
        );
    }

    pub unsafe fn monitor_function_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut function = Local::<Function>::new();
        if !helper.first_arg_as_function().to_local(function.p()) {
            return;
        }
        let mut name = function.get_name();
        if !name.is_string() || name.as_string().length() == 0 {
            name = function.get_inferred_name();
        }
        rt::object!(String16, function_name = to_protocol_string_with_type_check(info.get_isolate(), name));
        rt::object!(builder = String16Builder::construct());
        {
            rt::object!(t = String16::construct_from_str(c"console.log(\"function ".p()));
            builder.append(t);
        }
        if function_name.is_empty() {
            rt::object!(t = String16::construct_from_str(c"(anonymous function)".p()));
            builder.append(t);
        } else {
            builder.append(function_name);
        }
        {
            rt::object!(t = String16::construct_from_str(c" called\" + (typeof arguments !== \"undefined\" && arguments.length > 0 ? \" with arguments: \" + Array.prototype.join.call(arguments, \", \") : \"\")) && false".p()));
            builder.append(t);
        }
        let function_2 = function;
        let a = info.get_isolate();
        rt::object!(String16, t = builder.to_string());
        set_function_breakpoint(
            helper.p(),
            session_id,
            function_2,
            BreakpointSource::MonitorCommandBreakpointSource,
            to_v8_string(a, t),
            true,
        );
    }

    pub unsafe fn unmonitor_function_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let mut function = Local::<Function>::new();
        if !helper.first_arg_as_function().to_local(function.p()) {
            return;
        }
        set_function_breakpoint(
            helper.p(),
            session_id,
            function,
            BreakpointSource::MonitorCommandBreakpointSource,
            Local::new(),
            false,
        );
    }

    pub unsafe fn last_evaluation_result_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        rt::scoped!(shared_ptr<InjectedScript>, injected_script = helper.injected_script(session_id));
        if !injected_script.to_bool() {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(injected_script.last_evaluation_result());
    }
}

pub unsafe fn inspect_impl(
    info: Ptr<FunctionCallbackInfo<Value>>,
    value: Local<Value>,
    session_id: i32,
    request: InspectRequest,
    inspector: Ptr<V8InspectorImpl>,
    omit_focus: bool,
) {
    if matches!(request, InspectRequest::Regular) {
        Ptr::to(&mut info.get_return_value()).set_local(value);
    }
    rt::local!(args = ConsoleCallArguments::construct(info));
    rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), inspector));
    rt::scoped!(shared_ptr<InjectedScript>, injected_script = helper.injected_script(session_id));
    if !injected_script.to_bool() {
        return;
    }
    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped_object = unique_ptr::<RemoteObject, default_delete<RemoteObject>>::new());
    rt::local!(response, DispatchResponse);
    {
        rt::temp!(t, String16);
        rt::temp!(t_3, WrapOptions);
        rt::temp!(t_2, WrapOptions);
        injected_script.wrap_object(
            response,
            value,
            {
                t.p().construct_from_str(Ptr::new(rt::EMPTY.as_ptr()));
                t.live()
            },
            {
                *t_3.p().m() = WrapOptions {
                    mode: WrapMode::IdOnly,
                    serialization_options: WrapSerializationOptions {
                        max_depth: MAX_INT,
                        additional_parameters: Global::new(),
                    },
                };
                t_2.p().construct_move(t_3.live());
                t_2.live()
            },
            wrapped_object.p(),
        );
    }
    let _response = rt::guard(response);
    if !response.is_success() {
        return;
    }
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, hints = DictionaryValue::create());
    if matches!(request, InspectRequest::CopyToClipboard) {
        rt::temp!(t, String16);
        hints.set_boolean(
            {
                t.p().construct_from_str(c"copyToClipboard".p());
                t.live()
            },
            true,
        );
    } else if matches!(request, InspectRequest::QueryObjects) {
        rt::temp!(t, String16);
        hints.set_boolean(
            {
                t.p().construct_from_str(c"queryObjects".p());
                t.live()
            },
            true,
        );
    }
    if omit_focus {
        rt::temp!(t, String16);
        hints.set_boolean(
            {
                t.p().construct_from_str(c"omitFocus".p());
                t.live()
            },
            true,
        );
    }
    let session = helper.session(session_id);
    if !session.is_null() {
        session.runtime_agent().inspect(
            unique_ptr::new_move(wrapped_object.p()),
            unique_ptr::new_move(hints.p()),
            helper.context_id(),
        );
    }
}

impl V8Console {
    pub unsafe fn inspect_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        if info.length() < 1 {
            return;
        }
        let mut omit_focus = false;
        if info.length() >= 2 && info.index(1).is_object() {
            let isolate = info.get_isolate();
            let context = isolate.get_current_context();
            let options = info.index(1).as_();
            let mut focus_value = Local::<Value>::new();
            if !options
                .get(context, Local::from_local(to_v8_string_internalized_str(isolate, c"focus".p())))
                .to_local(focus_value.p())
            {
                return;
            }
            if focus_value.is_false() {
                omit_focus = true;
            }
        }
        inspect_impl(info, info.index(0), session_id, InspectRequest::Regular, self.m_inspector, omit_focus);
    }

    pub unsafe fn copy_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        if info.length() < 1 {
            return;
        }
        inspect_impl(info, info.index(0), session_id, InspectRequest::CopyToClipboard, self.m_inspector, false);
    }

    pub unsafe fn query_objects_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32) {
        if info.length() < 1 {
            return;
        }
        let mut arg = info.index(0);
        if arg.is_function() {
            let isolate = info.get_isolate();
            rt::object!(try_catch = TryCatch::construct(isolate));
            let mut prototype = Local::<Value>::new();
            if arg
                .as_function()
                .get(
                    isolate.get_current_context(),
                    Local::from_local(to_v8_string_internalized_str(isolate, c"prototype".p())),
                )
                .to_local(prototype.p())
                && prototype.is_object()
            {
                arg = prototype;
            }
            if try_catch.has_caught() {
                try_catch.re_throw();
                return;
            }
        }
        inspect_impl(info, arg, session_id, InspectRequest::QueryObjects, self.m_inspector, false);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn inspected_object(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32, num: u32) {
        rt::dcheck!(V8InspectorSessionImpl::INSPECTED_OBJECT_BUFFER_SIZE > num);
        rt::local!(args = ConsoleCallArguments::construct(info));
        rt::scoped!(
            ConsoleHelper,
            helper = ConsoleHelper::new(args, Ptr::to(&mut ConsoleContext::new()), self.m_inspector)
        );
        let session = helper.session(session_id);
        if !session.is_null() {
            let object = session.inspected_object(num);
            let isolate = info.get_isolate();
            if !object.is_null() {
                Ptr::to(&mut info.get_return_value()).set_local(object.get(isolate.get_current_context()));
            } else {
                Ptr::to(&mut info.get_return_value()).set_local(undefined(isolate));
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_memory_getter(&self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::get_current();
        let data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(isolate, self.p(), Self::POINTER_TAG));
        console.set_accessor_property(
            Local::from_local(to_v8_string_internalized_str(isolate, c"memory".p())),
            Ptr::to(&mut Function::make(
                context,
                Some(Self::call_plain_memory_getter_callback),
                data,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
            ))
            .to_local_checked(),
            Ptr::to(&mut Function::make(
                context,
                Some(Self::call_plain_memory_setter_callback),
                data,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            ))
            .to_local_checked(),
            NONE,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn install_async_stack_tagging_api(&self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::get_current();
        let data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(isolate, self.p(), Self::POINTER_TAG));
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        create_bound_function_property(
            context,
            console,
            data,
            c"createTask".p(),
            Some(Self::call_plain_create_task),
            SideEffectType::HasSideEffect,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_command_line_api(&self, context: Local<Context>, mut session_id: i32) -> Local<Object> {
        let isolate = Isolate::get_current();
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let command_line_api = Object::make(isolate);
        command_line_api
            .set_prototype(context, Local::from_local_primitive(null(isolate)))
            .from_maybe(Ptr::to(&mut false));
        // DCHECK(success);
        let console_data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(isolate, self.p(), Self::POINTER_TAG));
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dir".p(),
            Some(Self::call_plain_dir),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dirxml".p(),
            Some(Self::call_plain_dir_xml),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profile".p(),
            Some(Self::call_plain_profile),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profileEnd".p(),
            Some(Self::call_plain_profile_end),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"clear".p(),
            Some(Self::call_plain_clear),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"table".p(),
            Some(Self::call_plain_table),
            SideEffectType::HasSideEffect,
        );
        let session_data = make_garbage_collected_allocation_handle::<CommandLineAPIData, _, _, _, _>(
            isolate.get_cpp_heap().get_allocation_handle(),
            Ptr::to(&mut { self.p() }),
            session_id.p(),
        );
        let data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(
            isolate,
            session_data,
            CommandLineAPIData::POINTER_TAG,
        ));
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"keys".p(),
            Some(Self::call_plain_keys_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"values".p(),
            Some(Self::call_plain_values_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"debug".p(),
            Some(Self::call_plain_debug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"undebug".p(),
            Some(Self::call_plain_undebug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"monitor".p(),
            Some(Self::call_plain_monitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"unmonitor".p(),
            Some(Self::call_plain_unmonitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"inspect".p(),
            Some(Self::call_plain_inspect_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"copy".p(),
            Some(Self::call_plain_copy_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"queryObjects".p(),
            Some(Self::call_plain_query_objects_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$_".p(),
            Some(Self::call_plain_last_evaluation_result_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$0".p(),
            Some(Self::call_plain_inspected_object0),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$1".p(),
            Some(Self::call_plain_inspected_object1),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$2".p(),
            Some(Self::call_plain_inspected_object2),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$3".p(),
            Some(Self::call_plain_inspected_object3),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$4".p(),
            Some(Self::call_plain_inspected_object4),
            SideEffectType::HasNoSideEffect,
        );
        self.m_inspector.client().dyn_install_additional_command_line_api(context, command_line_api);
        command_line_api
    }
}

pub unsafe fn is_command_line_api_getter(name: Ptr<String16>) -> bool {
    if name.length() != 2 {
        return false;
    }
    // $0 ... $4, $_
    name.index(0) == b'$' as u16
        && ((name.index(1) >= b'0' as u16 && name.index(1) <= b'4' as u16) || name.index(1) == b'_' as u16)
}

impl CommandLineAPIScopeData {
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.m_command_line_api.p());
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<PrimitiveArray>>>(
            self.m_installed_methods.p(),
        );
    }
}

impl CommandLineAPIScope {
    pub unsafe fn accessor_getter_callback(name: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = info
            .data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>()
            .as_cpp_heap_external()
            .value::<CommandLineAPIScopeData>(
            isolate,
            CppHeapPointerTagRange::with_last(
                CommandLineAPIScopeData::POINTER_TAG,
                CommandLineAPIScopeData::POINTER_TAG,
            ),
        );
        check_not_null!(data, c"(data) != nullptr");
        let command_line_api = data.command_line_api(isolate);
        if command_line_api.base.is_empty() {
            use_2!(Use::new(Ptr::to(
                &mut info
                    .holder()
                    .delete(context, Local::<Value>::from_local_name(name))
                    .from_maybe(Ptr::to(&mut false))
            )));
            return;
        }
        let mut value = Local::<Value>::new();
        if !command_line_api.get(context, Local::from_local_name(name)).to_local(value.p()) {
            return;
        }
        if {
            rt::object!(
                String16,
                t = to_protocol_string_with_type_check(info.get_isolate(), Local::<Value>::from_local_name(name))
            );
            is_command_line_api_getter(t)
        } {
            // DCHECK(value->is_function());
            rt::object!(microtasks = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
            if value
                .as_function()
                .call(context, Local::from_local_object(command_line_api), 0, Ptr::null())
                .to_local(value.p())
            {
                Ptr::to(&mut info.get_return_value()).set_local(value);
            }
        } else {
            Ptr::to(&mut info.get_return_value()).set_local(value);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn accessor_getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe fn accessor_setter_callback(
        name: Local<Name>,
        value: Local<Value>,
        info: Ptr<PropertyCallbackInfo<Boolean>>,
    ) {
        let isolate = info.get_isolate();
        let context = isolate.get_current_context();
        let data = info
            .data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>()
            .as_cpp_heap_external()
            .value::<CommandLineAPIScopeData>(
            isolate,
            CppHeapPointerTagRange::with_last(
                CommandLineAPIScopeData::POINTER_TAG,
                CommandLineAPIScopeData::POINTER_TAG,
            ),
        );
        check_not_null!(data, c"(data) != nullptr");
        if data.command_line_api(isolate).base.is_empty() {
            return;
        }
        if !info.holder().delete(context, Local::from_local_name(name)).from_maybe(Ptr::to(&mut false)) {
            return;
        }
        if !info.holder().create_data_property(context, name, value).from_maybe(Ptr::to(&mut false)) {
            return;
        }
        let methods = data.installed_methods(isolate);
        let mut i: i32 = 0;
        'outer: while i < methods.length() {
            'next: {
                let method_name = methods.get(isolate, i);
                if !name.strict_equals(Local::from_local_primitive(method_name)) {
                    break 'next;
                }
                methods.set(isolate, i, undefined(isolate));
                break 'outer;
            }
            i += 1;
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn accessor_setter_callback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }
}

pub unsafe fn unsafe_command_line_api_fns() -> Ptr<SetStringView> {
    // "get"-ting these functions from the global proxy is considered a side-effect.
    // Otherwise, malicious sites could stash references to these functions through
    // previews / ValueMirror and use them across origin isolation.
    if UNSAFE_COMMAND_LINE_API_FNS_OBJECT_GUARD.begin() {
        UNSAFE_COMMAND_LINE_API_FNS_OBJECT.p().construct_from_string_view(initializer_list::of(&[
            string_view::of(c"debug"),
            string_view::of(c"undebug"),
            string_view::of(c"monitor"),
            string_view::of(c"unmonitor"),
            string_view::of(c"inspect"),
            string_view::of(c"copy"),
            string_view::of(c"queryObjects"),
        ]));
        UNSAFE_COMMAND_LINE_API_FNS_OBJECT_GUARD.end();
    }
    UNSAFE_COMMAND_LINE_API_FNS_OBJECT.p().get()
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
    isolate: Ptr<Isolate>,
) -> bool {
    rt::local!(name_str, string);
    {
        rt::object!(String16, t = to_protocol_string_with_type_check(isolate, Local::<Value>::from_local_name(name)));
        t.utf8(name_str);
    }
    let _name_str = rt::guard(name_str);
    if unsafe_command_line_api_fns().count_string_view(Ptr::to(&mut name_str.to_basic_string_view())) > 0 {
        return true;
    }
    let mut descriptor_val = Local::<Value>::new();
    if !command_line_api.get_own_property_descriptor(context, name).to_local(descriptor_val.p())
        || !descriptor_val.is_object()
    {
        return false;
    }
    let descriptor = descriptor_val.as_();
    let mut value = Local::<Value>::new();
    if !descriptor
        .get(
            context,
            Local::from_local(String::new_from_utf8_literal_with_type::<6, 6>(
                isolate,
                Ptr::new(rt::literal(b"value\0")),
                NewStringType::Normal,
            )),
        )
        .to_local(value.p())
    {
        return false;
    }
    is_api_function_with_side_effects(value)
}

impl CommandLineAPIScope {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(
        &self,
        context: Local<Context>,
        mut command_line_api: Local<Object>,
        global: Local<Object>,
    ) {
        self.m().m_isolate = Isolate::get_current();
        self.m().m_context = Global::with_isolate(self.m_isolate, context);
        self.m().m_global = Global::with_isolate(self.m_isolate, global);
        self.m_data.construct_command_line_api_scope_data(
            make_garbage_collected_allocation_handle::<CommandLineAPIScopeData, _, _, _, _>(
                self.m_isolate.get_cpp_heap().get_allocation_handle(),
                self.m_isolate.p(),
                command_line_api.p(),
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_746_VALUE.p() }),
        );
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let mut names = Local::<Array>::new();
        if !command_line_api.get_own_property_names(context).to_local(names.p()) {
            return;
        }
        let installed_methods = PrimitiveArray::make(self.m_isolate, names.length() as i32);
        self.m_data.set_installed_methods(self.m_isolate, installed_methods);
        let external_data = Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(
            self.m_isolate,
            self.m_data.get(),
            CommandLineAPIScopeData::POINTER_TAG,
        ));
        let mut i: u32 = 0;
        while i < names.length() {
            'next: {
                let mut name = Local::<Value>::new();
                if !names.get_u32(context, i).to_local(name.p()) || !name.is_name() {
                    break 'next;
                }
                if global.has_real_named_property(context, name.as_name()).from_maybe(Ptr::to(&mut true)) {
                    break 'next;
                }
                let get_accessor_side_effect_type: SideEffectType =
                    if is_unsafe_command_line_api_fn(context, command_line_api, name.as_name(), self.isolate()) {
                        SideEffectType::HasSideEffect
                    } else {
                        SideEffectType::HasNoSideEffect
                    };
                if !global
                    .set_native_data_property(
                        context,
                        name.as_name(),
                        Some(Self::accessor_getter_callback_plain),
                        Some(Self::accessor_setter_callback_plain),
                        external_data,
                        DONT_ENUM,
                        get_accessor_side_effect_type,
                        SideEffectType::HasSideEffect,
                    )
                    .from_maybe(Ptr::to(&mut false))
                {
                    break 'next;
                }
                installed_methods.set(self.m_isolate, i as i32, Local::from_local_name(name.as_name()));
            }
            i += 1;
        }
    }

    pub unsafe fn destroy(&self) {
        'body: {
            self.m_data.clear_command_line_api();
            if self.m_isolate.is_execution_terminating() {
                break 'body;
            }
            rt::object!(
                microtasks_scope = MicrotasksScope::construct(self.context(), MicrotasksScopeType::DoNotRunMicrotasks)
            );
            let names = self.m_data.installed_methods(self.m_isolate);
            if names.base.is_empty() {
                break 'body;
            }
            let mut i: i32 = 0;
            while i < names.length() {
                let name = names.get(self.m_isolate, i);
                if name.is_name() {
                    let mut descriptor = Local::<Value>::new();
                    self.global().get_own_property_descriptor(self.context(), name.as_name()).to_local(descriptor.p());
                }
                i += 1;
            }
        }
        self.m_data.destroy();
        self.m_global.destroy();
        self.m_context.destroy();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_console.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
