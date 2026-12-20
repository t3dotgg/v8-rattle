// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::gen_::src::inspector::protocol::Runtime;
use crate::gen_::src::inspector::protocol::Console::{
    CONSOLE_API, ConsoleMessage, ConsoleMessageBuilder, Frontend, LEVEL_ENUM_DEBUG, LEVEL_ENUM_ERROR, LEVEL_ENUM_INFO,
    LEVEL_ENUM_LOG, LEVEL_ENUM_WARNING,
};
use crate::gen_::src::inspector::protocol::Protocol::StringValue;
use crate::gen_::src::inspector::protocol::Runtime::{
    ASSERT, CLEAR, COUNT, DEBUG, DIR, DIRXML, END_GROUP, ERROR, ExceptionDetails, ExceptionDetailsBuilder, INFO, LOG,
    REMOTE_OBJECT_TYPE_ENUM_STRING, RemoteObject, RemoteObjectBuilder, START_GROUP, START_GROUP_COLLAPSED, TABLE,
    TIME_END, TRACE, WARNING,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{StringView, V8InspectorClientVtable, V8StackTrace};
use crate::include::v8_internal::WrappedIteratorArray;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{BigInt, Boolean, Number, String, Symbol};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_value::Value;
use crate::lib::deque::deque;
use crate::lib::functional::{LessVoid, __policy_storage, function};
use crate::lib::map::{MapF64, MapI32I32PairPairAllocator, MapPerContextData, __map_iterator, eq, ne};
use crate::lib::memory::{
    UniquePtrConsoleMessage, UniquePtrDictionaryValue, UniquePtrExceptionDetails, UniquePtrRemoteObjectUniquePtrVector,
    UniquePtrRemoteObject_2, UniquePtrStackTrace_2, UniquePtrStringValue, UniquePtrV8ConsoleMessage,
    UniquePtrV8StackTraceImpl, UniquePtrValue, default_delete, make_shared_0_2, make_unique, shared_ptr,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseScriptOrigin, OptionalMoveBaseString16, optional, optional_2};
use crate::lib::set::SetString16;
use crate::lib::span::SpanValue;
use crate::lib::tree::{
    TreeIteratorF64_2, TreeIteratorI32I32PairValueType, TreeIteratorPerContextData, TreeNodePerContextData,
    __tree_node, ne_tree_const_iterator,
};
use crate::lib::utility::{
    PairI32PairConstF64, PairI32PairConstI32String16, __lazy_synth_three_way_comparator, make_pair_ref, pair,
};
use crate::lib::vector::{VectorRemoteObject, VectorV8StackFrame, VectorValueGlobalSharedPtrAllocator};
use crate::opaque::{ValueTypeF64, ValueTypeI32I32};
use crate::src::base::logging::unreachable;
use crate::src::base::small_vector::Construct_2;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::debug::debug_interface::{PostponeInterruptsScope, estimated_value_size, get_script_origin};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_string_view};
use crate::src::inspector::v8_console_agent_impl::V8ConsoleAgentImpl;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum V8MessageOrigin {
    Console,
    Exception,
    RevokedException,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConsoleAPIType {
    Log,
    Debug,
    Info,
    Error,
    Warning,
    Dir,
    DirXML,
    Table,
    Trace,
    StartGroup,
    StartGroupCollapsed,
    EndGroup,
    Clear,
    Assert,
    TimeEnd,
    Count,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessage {
    pub m_origin: V8MessageOrigin,
    pub m_timestamp: f64,
    pub m_message: String16,
    pub m_url: String16,
    pub m_line_number: u32,
    pub m_column_number: u32,
    /// V8ConsoleMessage needs to be copyable to prevent a UAF. See
    /// https://crbug.com/485672657.
    pub m_stack_trace: shared_ptr<V8StackTraceImpl>,
    pub m_script_id: i32,
    pub m_context_id: i32,
    pub m_type: ConsoleAPIType,
    pub m_exception_id: u32,
    pub m_revoked_exception_id: u32,
    pub m_v8_size: i32,
    pub m_arguments: VectorValueGlobalSharedPtrAllocator,
    pub m_detailed_message: String16,
    pub m_console_context: String16,
}

impl V8ConsoleMessage {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).m_origin = (*p1).m_origin;
        (*this).m_timestamp = (*p1).m_timestamp;
        String16::construct_copy(&raw mut (*this).m_message, &raw const (*p1).m_message);
        String16::construct_copy(&raw mut (*this).m_url, &raw const (*p1).m_url);
        (*this).m_line_number = (*p1).m_line_number;
        (*this).m_column_number = (*p1).m_column_number;
        (*this).m_stack_trace = <shared_ptr<V8StackTraceImpl>>::new_copy((*p1).m_stack_trace);
        (*this).m_script_id = (*p1).m_script_id;
        (*this).m_context_id = (*p1).m_context_id;
        (*this).m_type = (*p1).m_type;
        (*this).m_exception_id = (*p1).m_exception_id;
        (*this).m_revoked_exception_id = (*p1).m_revoked_exception_id;
        (*this).m_v8_size = (*p1).m_v8_size;
        VectorValueGlobalSharedPtrAllocator::construct_copy_vector_7(
            &raw mut (*this).m_arguments,
            &raw const (*p1).m_arguments,
        );
        String16::construct_copy(&raw mut (*this).m_detailed_message, &raw const (*p1).m_detailed_message);
        String16::construct_copy(&raw mut (*this).m_console_context, &raw const (*p1).m_console_context);
    }

    #[inline]
    pub unsafe fn context_id(this: *const Self) -> i32 { (*this).m_context_id }

    #[inline]
    pub unsafe fn estimated_size(this: *const Self) -> i32 {
        (*this)
            .m_v8_size
            .wrapping_add(String16::length(&raw const (*this).m_message).wrapping_mul(size_of::<u16>()) as i32)
    }
}

impl rt::Destroy for V8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ConsoleMessage) { V8ConsoleMessage::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_context_group_id: i32,
    pub m_id: usize,
    pub m_estimated_size: i32,
    pub m_messages: deque<UniquePtrV8ConsoleMessage>,
    pub m_data: MapPerContextData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStoragePerContextData {
    pub m_reported_deprecation_messages: SetString16,
    /// Corresponds to https://console.spec.whatwg.org/#count-map
    pub m_counters: MapI32I32PairPairAllocator,
    /// Corresponds to https://console.spec.whatwg.org/#timer-table
    pub m_timers: MapF64,
}

impl V8ConsoleMessageStorage {
    /// A monotonically increasing id assigned by V8InspectorImpl when this
    /// storage instance was created.
    #[inline]
    pub unsafe fn id(this: *const Self) -> usize { (*this).m_id }

    #[inline]
    pub unsafe fn messages(this: *const Self) -> *const deque<UniquePtrV8ConsoleMessage> {
        &raw const (*this).m_messages
    }
}

impl V8ConsoleMessageStoragePerContextData {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SetString16::construct(&raw mut (*this).m_reported_deprecation_messages);
        MapI32I32PairPairAllocator::construct(&raw mut (*this).m_counters);
        MapF64::construct(&raw mut (*this).m_timers);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapF64::destroy_7(&raw mut (*this).m_timers);
        MapI32I32PairPairAllocator::destroy_7(&raw mut (*this).m_counters);
        SetString16::destroy_3(&raw mut (*this).m_reported_deprecation_messages);
    }
}

impl Construct_2 for V8ConsoleMessageStoragePerContextData {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { V8ConsoleMessageStoragePerContextData::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for V8ConsoleMessageStoragePerContextData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { V8ConsoleMessageStoragePerContextData::destroy(this) }
}

pub unsafe fn console_api_type_value(ret: *mut String16, type_: ConsoleAPIType) {
    match type_ {
        ConsoleAPIType::Log => {
            String16::construct_from_str(ret, *LOG.p());
        }
        ConsoleAPIType::Debug => {
            String16::construct_from_str(ret, *DEBUG.p());
        }
        ConsoleAPIType::Info => {
            String16::construct_from_str(ret, *INFO.p());
        }
        ConsoleAPIType::Error => {
            String16::construct_from_str(ret, *ERROR.p());
        }
        ConsoleAPIType::Warning => {
            String16::construct_from_str(ret, *WARNING.p());
        }
        ConsoleAPIType::Clear => {
            String16::construct_from_str(ret, *CLEAR.p());
        }
        ConsoleAPIType::Dir => {
            String16::construct_from_str(ret, *DIR.p());
        }
        ConsoleAPIType::DirXML => {
            String16::construct_from_str(ret, *DIRXML.p());
        }
        ConsoleAPIType::Table => {
            String16::construct_from_str(ret, *TABLE.p());
        }
        ConsoleAPIType::Trace => {
            String16::construct_from_str(ret, *TRACE.p());
        }
        ConsoleAPIType::StartGroup => {
            String16::construct_from_str(ret, *START_GROUP.p());
        }
        ConsoleAPIType::StartGroupCollapsed => {
            String16::construct_from_str(ret, *START_GROUP_COLLAPSED.p());
        }
        ConsoleAPIType::EndGroup => {
            String16::construct_from_str(ret, *END_GROUP.p());
        }
        ConsoleAPIType::Assert => {
            String16::construct_from_str(ret, *ASSERT.p());
        }
        ConsoleAPIType::TimeEnd => {
            String16::construct_from_str(ret, *TIME_END.p());
        }
        ConsoleAPIType::Count => {
            String16::construct_from_str(ret, *COUNT.p());
        }
    }
}

pub static GLOBAL_CONSOLE_MESSAGE_HANDLE_LABEL: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"DevTools console"));

pub const MAX_CONSOLE_MESSAGE_COUNT: u32 = 1000;

pub const MAX_CONSOLE_MESSAGE_V8_SIZE: i32 = 10 * 1024 * 1024;

pub const MAX_ARRAY_ITEMS_LIMIT: u32 = 10000;

pub const MAX_STACK_DEPTH_LIMIT: u32 = 32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ValueStringBuilder {
    pub m_array_limit: u32,
    pub m_isolate: *mut Isolate,
    pub m_builder: String16Builder,
    pub m_visited_arrays: LocalVector<Array>,
    pub m_try_catch: TryCatch,
    pub m_context: Local<Context>,
}

impl V8ValueStringBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TryCatch::destroy(&raw mut (*this).m_try_catch);
        LocalVector::<Array>::destroy(&raw mut (*this).m_visited_arrays);
        String16Builder::destroy(&raw mut (*this).m_builder);
    }
}

pub type V8ValueStringBuilderEnum = u32;
impl V8ValueStringBuilder {
    pub const IGNORE_NULL: V8ValueStringBuilderEnum = 1 << 0;
    pub const IGNORE_UNDEFINED: V8ValueStringBuilderEnum = 1 << 1;

    #[inline]
    pub unsafe fn to_string_with_value(ret: *mut String16, value: Local<Value>, context: Local<Context>) {
        rt::object!(builder = Self::construct(context));
        if !Self::append_value(builder, value, 0) {
            String16::construct(ret);
            return;
        }
        Self::to_string(ret, builder);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, context: Local<Context>) {
        (*this).m_array_limit = MAX_ARRAY_ITEMS_LIMIT;
        (*this).m_isolate = Isolate::get_current();
        String16Builder::construct(&raw mut (*this).m_builder);
        (*this).m_visited_arrays = LocalVector::<Array>::new(Isolate::get_current());
        TryCatch::construct(&raw mut (*this).m_try_catch, Isolate::get_current());
        (*this).m_context = context;
    }

    #[inline]
    pub unsafe fn append_value(this: *mut Self, mut value: Local<Value>, ignore_options: u32) -> bool {
        if value.base.base.is_empty() {
            return true;
        }
        if (ignore_options & Self::IGNORE_NULL) != 0 && Value::is_null(Local::<Value>::arrow(&raw const value)) {
            return true;
        }
        if (ignore_options & Self::IGNORE_UNDEFINED) != 0
            && Value::is_undefined(Local::<Value>::arrow(&raw const value))
        {
            return true;
        }
        if Value::is_bigint_object(Local::<Value>::arrow(&raw const value)) {
            value = Local::<Value>::from_local_bigint(BigIntObject::value_of(Local::<BigIntObject>::arrow(
                &value.as_bigint_object(),
            )));
        } else if Value::is_boolean_object(Local::<Value>::arrow(&raw const value)) {
            value = Local::<Value>::from_local_boolean(Boolean::make(
                (*this).m_isolate,
                BooleanObject::value_of(Local::<BooleanObject>::arrow(&value.as_boolean_object())),
            ));
        } else if Value::is_number_object(Local::<Value>::arrow(&raw const value)) {
            value = Local::<Value>::from_local_number(Number::make_f64(
                (*this).m_isolate,
                NumberObject::value_of(Local::<NumberObject>::arrow(&value.as_number_object())),
            ));
        } else if Value::is_string_object(Local::<Value>::arrow(&raw const value)) {
            value = Local::<Value>::from_local(StringObject::value_of(Local::<StringObject>::arrow(
                &value.as_string_object(),
            )));
        } else if Value::is_symbol_object(Local::<Value>::arrow(&raw const value)) {
            value = Local::<Value>::from_local_symbol(SymbolObject::value_of(Local::<SymbolObject>::arrow(
                &value.as_symbol_object(),
            )));
        }
        if Value::is_string(Local::<Value>::arrow(&raw const value)) {
            return Self::append_string(this, value.as_string());
        }
        if Value::is_bigint(Local::<Value>::arrow(&raw const value)) {
            return Self::append_bigint(this, value.as_bigint());
        }
        if Value::is_symbol(Local::<Value>::arrow(&raw const value)) {
            return Self::append_symbol(this, value.as_symbol());
        }
        if Value::is_array(Local::<Value>::arrow(&raw const value)) {
            return Self::append(this, value.as_array());
        }
        if Value::is_proxy(Local::<Value>::arrow(&raw const value)) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"[object Proxy]".as_ptr());
                String16Builder::append(&raw mut (*this).m_builder, t.live());
            }
            return true;
        }
        if Value::is_object(Local::<Value>::arrow(&raw const value))
            && !Value::is_date(Local::<Value>::arrow(&raw const value))
            && !Value::is_function(Local::<Value>::arrow(&raw const value))
            && !Value::is_native_error(Local::<Value>::arrow(&raw const value))
            && !Value::is_regexp(Local::<Value>::arrow(&raw const value))
        {
            let object = value.as_();
            let mut string_value = Local::<String>::new();
            if MaybeLocal::<String>::to_local(
                &Object::object_proto_to_string(Local::<Object>::arrow(&raw const object), (*this).m_context),
                &raw mut string_value,
            ) {
                return Self::append_string(this, string_value);
            }
            if TryCatch::has_terminated(&raw const (*this).m_try_catch) {
                return false;
            }
        }
        let mut string_value = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<Value>::arrow(&raw const value), (*this).m_context),
            &raw mut string_value,
        ) {
            return false;
        }
        Self::append_string(this, string_value)
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, array: Local<Array>) -> bool {
        let mut begin = LocalVector::<Array>::begin(&raw mut (*this).m_visited_arrays);
        let end = LocalVector::<Array>::end(&raw mut (*this).m_visited_arrays);
        while !WrappedIteratorArray::eq(&raw const begin, &raw const end) {
            let it = begin.deref() as *const Local<Array>;
            if Local::<Array>::eq::<Array>(it, &raw const array) {
                return true;
            }
            WrappedIteratorArray::inc(&raw mut begin);
        }
        let length = Array::length(Local::<Array>::arrow(&raw const array));
        if length > (*this).m_array_limit {
            return false;
        }
        if LocalVector::<Array>::size(&raw const (*this).m_visited_arrays) > MAX_STACK_DEPTH_LIMIT as usize {
            return false;
        }
        let mut result = true;
        (*this).m_array_limit = (*this).m_array_limit.wrapping_sub(length);
        LocalVector::<Array>::push_back(&raw mut (*this).m_visited_arrays, array);
        for i in 0..length {
            if i != 0 {
                String16Builder::append_i8(&raw mut (*this).m_builder, b',' as i8);
            }
            let mut value = Local::<Value>::new();
            if !MaybeLocal::<Value>::to_local(
                &Object::get_u32(Local::<Array>::arrow(&raw const array) as *mut Object, (*this).m_context, i),
                &raw mut value,
            ) {
                if TryCatch::has_terminated(&raw const (*this).m_try_catch) {
                    result = false;
                    break;
                }
                continue;
            }
            if !Self::append_value(this, value, Self::IGNORE_NULL | Self::IGNORE_UNDEFINED)
                || TryCatch::has_terminated(&raw const (*this).m_try_catch)
            {
                result = false;
                break;
            }
        }
        LocalVector::<Array>::pop_back(&raw mut (*this).m_visited_arrays);
        result
    }

    #[inline]
    pub unsafe fn append_symbol(this: *mut Self, symbol: Local<Symbol>) -> bool {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"Symbol(".as_ptr());
            String16Builder::append(&raw mut (*this).m_builder, t.live());
        }
        let result = Self::append_value(
            this,
            Symbol::description(Local::<Symbol>::arrow(&raw const symbol), (*this).m_isolate),
            Self::IGNORE_UNDEFINED,
        );
        String16Builder::append_i8(&raw mut (*this).m_builder, b')' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_bigint(this: *mut Self, bigint: Local<BigInt>) -> bool {
        let mut bigint_string = Local::<String>::new();
        if !MaybeLocal::<String>::to_local(
            &Value::to_string(Local::<BigInt>::arrow(&raw const bigint) as *const Value, (*this).m_context),
            &raw mut bigint_string,
        ) {
            return false;
        }
        let result = Self::append_string(this, bigint_string);
        if TryCatch::has_caught(&raw const (*this).m_try_catch) {
            return false;
        }
        String16Builder::append_i8(&raw mut (*this).m_builder, b'n' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_string(this: *mut Self, string: Local<String>) -> bool {
        if TryCatch::has_caught(&raw const (*this).m_try_catch) {
            return false;
        }
        if !string.base.base.is_empty() {
            {
                rt::temp!(t, String16);
                to_protocol_string(t.p(), (*this).m_isolate, string);
                String16Builder::append(&raw mut (*this).m_builder, t.live());
            }
        }
        true
    }

    #[inline]
    pub unsafe fn to_string(ret: *mut String16, this: *mut Self) {
        if TryCatch::has_caught(&raw const (*this).m_try_catch) {
            String16::construct(ret);
            return;
        }
        String16Builder::to_string(ret, &raw mut (*this).m_builder);
    }
}

impl rt::Destroy for V8ValueStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ValueStringBuilder) { V8ValueStringBuilder::destroy(this) }
}

impl V8ConsoleMessage {
    pub unsafe fn construct(this: *mut Self, origin: V8MessageOrigin, timestamp: f64, message: *const String16) {
        (*this).m_origin = origin;
        (*this).m_timestamp = timestamp;
        String16::construct_copy(&raw mut (*this).m_message, message);
        String16::construct(&raw mut (*this).m_url);
        (*this).m_line_number = 0;
        (*this).m_column_number = 0;
        (*this).m_stack_trace = <shared_ptr<V8StackTraceImpl>>::new();
        (*this).m_script_id = 0;
        (*this).m_context_id = 0;
        (*this).m_type = ConsoleAPIType::Log;
        (*this).m_exception_id = 0;
        (*this).m_revoked_exception_id = 0;
        (*this).m_v8_size = 0;
        (*this).m_arguments = VectorValueGlobalSharedPtrAllocator::new();
        String16::construct(&raw mut (*this).m_detailed_message);
        String16::construct(&raw mut (*this).m_console_context);
    }

    pub unsafe fn destroy(this: *mut Self) {
        String16::destroy(&raw mut (*this).m_console_context);
        String16::destroy(&raw mut (*this).m_detailed_message);
        VectorValueGlobalSharedPtrAllocator::destroy_2(&raw mut (*this).m_arguments);
        <shared_ptr<V8StackTraceImpl>>::destroy(&raw mut (*this).m_stack_trace);
        String16::destroy(&raw mut (*this).m_url);
        String16::destroy(&raw mut (*this).m_message);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for V8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { V8ConsoleMessage::destroy(this) }
}

impl V8ConsoleMessage {
    pub unsafe fn set_location(
        this: *mut Self,
        url: *const String16,
        line_number: u32,
        column_number: u32,
        mut stack_trace: UniquePtrV8StackTraceImpl,
        script_id: i32,
    ) {
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let data_uri_prefix: *const i8 = c"data:".as_ptr();
        if {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            String16::substring(t.p(), url, 0, rt::strlen(data_uri_prefix));
            String16::eq(t.live(), {
                String16::construct_from_str(t_2.p(), data_uri_prefix);
                t_2.live()
            })
        } {
            {
                rt::temp!(t, String16);
                String16::construct(t.p());
                String16::assign_move(&raw mut (*this).m_url, t.live());
            }
        } else {
            String16::assign(&raw mut (*this).m_url, url);
        }
        (*this).m_line_number = line_number;
        (*this).m_column_number = column_number;
        <shared_ptr<V8StackTraceImpl>>::assign_unique_ptr::<UniquePtrV8StackTraceImpl, default_delete<V8StackTraceImpl>>(
            &raw mut (*this).m_stack_trace,
            &raw mut stack_trace,
        );
        (*this).m_script_id = script_id;
        if {
            rt::temp!(t, VectorV8StackFrame);
            (*this).m_script_id == 0
                && (*this).m_stack_trace.to_bool()
                && !VectorV8StackFrame::empty({
                    let object = (*this).m_stack_trace.arrow() as *const V8StackTraceImpl;
                    V8StackTraceImpl::frames(t.p(), object);
                    t.live()
                })
        } {
            {
                rt::temp!(t, VectorV8StackFrame);
                let object = (*this).m_stack_trace.arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::frames(t.p(), object);
                (*this).m_script_id = (*VectorV8StackFrame::index(t.live(), 0)).script_id;
            }
        }
    }

    pub unsafe fn report_to_frontend(this: *const Self, frontend: *mut Frontend) {
        rt::object!(level_ = String16::construct_from_str(*LEVEL_ENUM_LOG.p()));
        if matches!((*this).m_type, ConsoleAPIType::Debug | ConsoleAPIType::Count | ConsoleAPIType::TimeEnd) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *LEVEL_ENUM_DEBUG.p());
                String16::assign_move(level_, t.live());
            }
        } else if matches!((*this).m_type, ConsoleAPIType::Error | ConsoleAPIType::Assert) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *LEVEL_ENUM_ERROR.p());
                String16::assign_move(level_, t.live());
            }
        } else if matches!((*this).m_type, ConsoleAPIType::Warning) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *LEVEL_ENUM_WARNING.p());
                String16::assign_move(level_, t.live());
            }
        } else if matches!((*this).m_type, ConsoleAPIType::Info) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), *LEVEL_ENUM_INFO.p());
                String16::assign_move(level_, t.live());
            }
        }
        rt::scoped!(
            UniquePtrConsoleMessage,
            result = {
                rt::temp!(t, ConsoleMessageBuilder<0>);
                rt::temp!(t_2, String16);
                *t.p() = ConsoleMessage::create();
                ConsoleMessageBuilder::<14>::build(ConsoleMessageBuilder::<6>::set_text(
                    ConsoleMessageBuilder::<2>::set_level(
                        ConsoleMessageBuilder::<0>::set_source(t.live(), {
                            String16::construct_from_str(t_2.p(), *CONSOLE_API.p());
                            t_2.live()
                        }),
                        level_,
                    ),
                    &raw const (*this).m_message,
                ))
            }
        );
        if (*this).m_line_number != 0 {
            ConsoleMessage::set_line(result.arrow(), (*this).m_line_number as i32);
        }
        if (*this).m_column_number != 0 {
            ConsoleMessage::set_column(result.arrow(), (*this).m_column_number as i32);
        }
        if !String16::is_empty(&raw const (*this).m_url) {
            ConsoleMessage::set_url(result.arrow(), &raw const (*this).m_url);
        }
        Frontend::message_added(frontend, UniquePtrConsoleMessage::new_move(&raw mut result));
    }

    pub unsafe fn wrap_arguments(
        this: *const Self,
        session: *mut V8InspectorSessionImpl,
        generate_preview: bool,
    ) -> UniquePtrRemoteObjectUniquePtrVector {
        let inspector = V8InspectorSessionImpl::inspector(session);
        let context_group_id = V8InspectorSessionImpl::context_group_id(session);
        let context_id = (*this).m_context_id;
        if VectorValueGlobalSharedPtrAllocator::empty(&raw const (*this).m_arguments) || context_id == 0 {
            return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = V8InspectorImpl::get_context_with_context_id(inspector, context_group_id, context_id)
        );
        if !inspected_context.to_bool() {
            return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = InspectedContext::isolate(inspected_context.arrow());
        // Wrapping the arguments can run JavaScript (i.e. getters while building
        // previews or custom formatters), which might terminate execution. Don't
        // call into V8 anymore in that case, since the next V8 API call would clear
        // the pending termination exception.
        if Isolate::is_execution_terminating(isolate) {
            return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = InspectedContext::context(inspected_context.arrow());
        rt::scoped!(
            UniquePtrRemoteObjectUniquePtrVector,
            args = make_unique::<VectorRemoteObject>(VectorRemoteObject::new())
        );
        let value = PersistentBase::<Value>::get(
            (*VectorValueGlobalSharedPtrAllocator::index_const(&raw const (*this).m_arguments, 0)).arrow()
                as *const PersistentBase<Value>,
            isolate,
        );
        if Value::is_object(Local::<Value>::arrow(&raw const value))
            && matches!((*this).m_type, ConsoleAPIType::Table)
            && generate_preview
        {
            let mut columns = MaybeLocal::<Array>::new();
            if VectorValueGlobalSharedPtrAllocator::size(&raw const (*this).m_arguments) > 1 {
                let second_argument = PersistentBase::<Value>::get(
                    (*VectorValueGlobalSharedPtrAllocator::index_const(&raw const (*this).m_arguments, 1)).arrow()
                        as *const PersistentBase<Value>,
                    isolate,
                );
                if Value::is_array(Local::<Value>::arrow(&raw const second_argument)) {
                    columns = MaybeLocal::<Array>::from_local(second_argument.as_array());
                } else if Value::is_string(Local::<Value>::arrow(&raw const second_argument)) {
                    rt::object!(try_catch = TryCatch::construct(isolate));
                    let array = Array::make(isolate, 0);
                    if Object::set_u32(
                        Local::<Array>::arrow(&raw const array) as *mut Object,
                        context,
                        0,
                        second_argument,
                    )
                    .is_just()
                    {
                        columns = MaybeLocal::<Array>::from_local(array);
                    }
                    if TryCatch::has_terminated(try_catch) {
                        return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(
                            std::ptr::null_mut::<rt::c_void>(),
                        );
                    }
                }
            }
            rt::scoped!(
                UniquePtrRemoteObject_2,
                wrapped = V8InspectorSessionImpl::wrap_table(session, context, value.as_(), columns)
            );
            <shared_ptr<InspectedContext>>::assign_move(
                &raw mut inspected_context,
                &mut rt::scoped(V8InspectorImpl::get_context_with_context_id(inspector, context_group_id, context_id))
                    .0,
            );
            if !inspected_context.to_bool() {
                return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
            if wrapped.to_bool() {
                VectorRemoteObject::emplace_back_13::<*mut UniquePtrRemoteObject_2>(args.arrow(), &raw mut wrapped);
            } else {
                UniquePtrRemoteObjectUniquePtrVector::assign_mutrtcvoid_remote_object(
                    &raw mut args,
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        } else {
            let mut i: usize = 0;
            while i < VectorValueGlobalSharedPtrAllocator::size(&raw const (*this).m_arguments) {
                {
                    rt::scoped!(
                        UniquePtrRemoteObject_2,
                        wrapped = {
                            rt::temp!(t, String16);
                            V8InspectorSessionImpl::wrap_object_string16(
                                session,
                                context,
                                PersistentBase::<Value>::get(
                                    (*VectorValueGlobalSharedPtrAllocator::index_const(
                                        &raw const (*this).m_arguments,
                                        i,
                                    ))
                                    .arrow() as *const PersistentBase<Value>,
                                    isolate,
                                ),
                                {
                                    String16::construct_from_str(t.p(), c"console".as_ptr());
                                    t.live()
                                },
                                generate_preview,
                            )
                        }
                    );
                    <shared_ptr<InspectedContext>>::assign_move(
                        &raw mut inspected_context,
                        &mut rt::scoped(V8InspectorImpl::get_context_with_context_id(
                            inspector,
                            context_group_id,
                            context_id,
                        ))
                        .0,
                    );
                    if !inspected_context.to_bool() {
                        return UniquePtrRemoteObjectUniquePtrVector::from_mutrtcvoid(
                            std::ptr::null_mut::<rt::c_void>(),
                        );
                    }
                    if !wrapped.to_bool() {
                        UniquePtrRemoteObjectUniquePtrVector::assign_mutrtcvoid_remote_object(
                            &raw mut args,
                            std::ptr::null_mut::<rt::c_void>(),
                        );
                        break;
                    }
                    VectorRemoteObject::emplace_back_13::<*mut UniquePtrRemoteObject_2>(args.arrow(), &raw mut wrapped);
                }
                i += 1;
            }
        }
        UniquePtrRemoteObjectUniquePtrVector::new_move(&raw mut args)
    }

    pub unsafe fn report_to_frontend_with_session(
        this: *const Self,
        frontend: *mut Runtime::Frontend,
        session: *mut V8InspectorSessionImpl,
        generate_preview: bool,
    ) {
        let context_group_id = V8InspectorSessionImpl::context_group_id(session);
        let inspector = V8InspectorSessionImpl::inspector(session);
        // Protect against reentrant debugger calls via interrupts.
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(V8InspectorImpl::isolate(inspector)));
        let storage = V8InspectorImpl::console_message_storage(inspector, context_group_id);
        if storage.is_null() {
            return;
        }
        let storage_id = V8ConsoleMessageStorage::id(storage);
        if matches!((*this).m_origin, V8MessageOrigin::Exception) {
            let _scope = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
            let mut maybe_script_origin = get_script_origin(V8InspectorImpl::isolate(inspector), (*this).m_script_id);
            let is_shared_cross_origin: bool = if optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::to_bool_4(
                &raw const maybe_script_origin,
            ) {
                ScriptOrigin::options(optional_2::<ScriptOrigin, OptionalMoveBaseScriptOrigin>::arrow_mut_4(
                    &raw mut maybe_script_origin,
                ))
                .is_shared_cross_origin()
            } else {
                false
            };
            rt::scoped!(
                UniquePtrRemoteObject_2,
                exception = if is_shared_cross_origin {
                    Self::wrap_exception(this, session, generate_preview)
                } else {
                    UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
                }
            );
            let include_exception = is_shared_cross_origin && exception.to_bool();
            rt::scoped!(
                UniquePtrExceptionDetails,
                exception_details =
                    ExceptionDetailsBuilder::<30>::build(ExceptionDetailsBuilder::<14>::set_column_number(
                        ExceptionDetailsBuilder::<6>::set_line_number(
                            ExceptionDetailsBuilder::<2>::set_text(
                                ExceptionDetailsBuilder::<0>::set_exception_id(
                                    &mut rt::scoped(ExceptionDetails::create()).0,
                                    (*this).m_exception_id as i32
                                ),
                                if include_exception {
                                    &raw const (*this).m_message
                                } else if String16::length(&raw const (*this).m_detailed_message) != 0 {
                                    &raw const (*this).m_detailed_message
                                } else {
                                    &raw const (*this).m_message
                                }
                            ),
                            if (*this).m_line_number != 0 { (*this).m_line_number.wrapping_sub(1) } else { 0u32 }
                                as i32
                        ),
                        if (*this).m_column_number != 0 { (*this).m_column_number.wrapping_sub(1) } else { 0u32 }
                            as i32
                    ))
            );
            if (*this).m_script_id != 0 {
                {
                    rt::temp!(t, String16);
                    ExceptionDetails::set_script_id(exception_details.arrow(), {
                        String16::from_integer(t.p(), (*this).m_script_id);
                        t.live()
                    });
                }
            }
            if !String16::is_empty(&raw const (*this).m_url) {
                ExceptionDetails::set_url(exception_details.arrow(), &raw const (*this).m_url);
            }
            if (*this).m_stack_trace.to_bool() {
                ExceptionDetails::set_stack_trace(
                    exception_details.arrow(),
                    V8StackTraceImpl::build_inspector_object_impl(
                        (*this).m_stack_trace.arrow(),
                        V8InspectorImpl::debugger(inspector),
                    ),
                );
            }
            if (*this).m_context_id != 0 {
                ExceptionDetails::set_execution_context_id(exception_details.arrow(), (*this).m_context_id);
            }
            if include_exception {
                ExceptionDetails::set_exception(
                    exception_details.arrow(),
                    UniquePtrRemoteObject_2::new_move(&raw mut exception),
                );
            }
            rt::scoped!(UniquePtrDictionaryValue, data = Self::get_associated_exception_data(this, inspector, session));
            if data.to_bool() {
                ExceptionDetails::set_exception_meta_data(
                    exception_details.arrow(),
                    UniquePtrDictionaryValue::new_move(&raw mut data),
                );
            }
            Runtime::Frontend::exception_thrown(
                frontend,
                (*this).m_timestamp,
                UniquePtrExceptionDetails::new_move(&raw mut exception_details),
            );
            return;
        }
        if matches!((*this).m_origin, V8MessageOrigin::RevokedException) {
            Runtime::Frontend::exception_revoked(
                frontend,
                &raw const (*this).m_message,
                (*this).m_revoked_exception_id as i32,
            );
            return;
        }
        if matches!((*this).m_origin, V8MessageOrigin::Console) {
            rt::scoped!(
                UniquePtrRemoteObjectUniquePtrVector,
                arguments = Self::wrap_arguments(this, session, generate_preview)
            );
            let inspector_storage = V8InspectorImpl::console_message_storage(inspector, context_group_id);
            if inspector_storage.is_null() || V8ConsoleMessageStorage::id(inspector_storage) != storage_id {
                return;
            }
            if !arguments.to_bool() {
                UniquePtrRemoteObjectUniquePtrVector::assign_move_vector_unique_ptr_move(
                    &raw mut arguments,
                    &mut rt::scoped(make_unique::<VectorRemoteObject>(VectorRemoteObject::new())).0,
                );
                if !String16::is_empty(&raw const (*this).m_message) {
                    rt::scoped!(
                        UniquePtrRemoteObject_2,
                        message_arg = {
                            rt::temp!(t, RemoteObjectBuilder<0>);
                            rt::temp!(t_2, String16);
                            *t.p() = RemoteObject::create();
                            RemoteObjectBuilder::<2>::build(RemoteObjectBuilder::<0>::set_type(t.live(), {
                                String16::construct_from_str(t_2.p(), *REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                                t_2.live()
                            }))
                        }
                    );
                    RemoteObject::set_value(
                        message_arg.arrow(),
                        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(
                            &mut rt::scoped(StringValue::create(&raw const (*this).m_message)).0,
                        ),
                    );
                    VectorRemoteObject::emplace_back_13::<*mut UniquePtrRemoteObject_2>(
                        arguments.arrow(),
                        &raw mut message_arg,
                    );
                }
            }
            rt::scoped!(optional_2<String16, OptionalMoveBaseString16>, console_context = optional_2::<String16, OptionalMoveBaseString16>::new());
            if !String16::is_empty(&raw const (*this).m_console_context) {
                optional_2::<String16, OptionalMoveBaseString16>::assign_v::<*const String16>(
                    &raw mut console_context,
                    &raw const (*this).m_console_context,
                );
            }
            rt::scoped!(UniquePtrStackTrace_2, stack_trace = UniquePtrStackTrace_2::new());
            if (*this).m_stack_trace.to_bool() {
                match (*this).m_type {
                    ConsoleAPIType::Assert
                    | ConsoleAPIType::Error
                    | ConsoleAPIType::Trace
                    | ConsoleAPIType::Warning => {
                        UniquePtrStackTrace_2::assign_move::<(), ()>(
                            &raw mut stack_trace,
                            &mut rt::scoped(V8StackTraceImpl::build_inspector_object_impl(
                                (*this).m_stack_trace.arrow(),
                                V8InspectorImpl::debugger(inspector),
                            ))
                            .0,
                        );
                    }
                    _ => {
                        UniquePtrStackTrace_2::assign_move::<(), ()>(
                            &raw mut stack_trace,
                            &mut rt::scoped(V8StackTraceImpl::build_inspector_object_impl_with_max_async_depth(
                                (*this).m_stack_trace.arrow(),
                                V8InspectorImpl::debugger(inspector),
                                0,
                            ))
                            .0,
                        );
                    }
                }
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, optional_2<String16, OptionalMoveBaseString16>);
                console_api_type_value(t.p(), (*this).m_type);
                Runtime::Frontend::console_api_called(
                    frontend,
                    t.live(),
                    UniquePtrRemoteObjectUniquePtrVector::new_move(&raw mut arguments),
                    (*this).m_context_id,
                    (*this).m_timestamp,
                    UniquePtrStackTrace_2::new_move(&raw mut stack_trace),
                    {
                        optional_2::<String16, OptionalMoveBaseString16>::construct_move_optional_move(
                            t_2.p(),
                            &raw mut console_context,
                        );
                        t_2.live()
                    },
                );
            }
            return;
        }
        unreachable!()
    }

    pub unsafe fn get_associated_exception_data(
        this: *const Self,
        inspector: *mut V8InspectorImpl,
        session: *mut V8InspectorSessionImpl,
    ) -> UniquePtrDictionaryValue {
        if VectorValueGlobalSharedPtrAllocator::empty(&raw const (*this).m_arguments) || (*this).m_context_id == 0 {
            return UniquePtrDictionaryValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = V8InspectorImpl::isolate(inspector);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let maybe_exception = MaybeLocal::<Value>::from_local(PersistentBase::<Value>::get(
            (*VectorValueGlobalSharedPtrAllocator::index_const(&raw const (*this).m_arguments, 0)).arrow()
                as *const PersistentBase<Value>,
            isolate,
        ));
        let mut exception = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(&raw const maybe_exception, &raw mut exception) {
            return UniquePtrDictionaryValue::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        V8InspectorImpl::get_associated_exception_data_for_protocol(inspector, exception)
    }

    pub unsafe fn wrap_exception(
        this: *const Self,
        session: *mut V8InspectorSessionImpl,
        generate_preview: bool,
    ) -> UniquePtrRemoteObject_2 {
        if VectorValueGlobalSharedPtrAllocator::empty(&raw const (*this).m_arguments) || (*this).m_context_id == 0 {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = V8InspectorImpl::get_context_with_context_id(
                V8InspectorSessionImpl::inspector(session),
                V8InspectorSessionImpl::context_group_id(session),
                (*this).m_context_id
            )
        );
        if !inspected_context.to_bool() {
            return UniquePtrRemoteObject_2::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let isolate = InspectedContext::isolate(inspected_context.arrow());
        let _handles = rt::scoped(HandleScope::new(isolate));
        // TODO(dgozman): should we use different object group?
        {
            rt::temp!(t, String16);
            V8InspectorSessionImpl::wrap_object_string16(
                session,
                InspectedContext::context(inspected_context.arrow()),
                PersistentBase::<Value>::get(
                    (*VectorValueGlobalSharedPtrAllocator::index_const(&raw const (*this).m_arguments, 0)).arrow()
                        as *const PersistentBase<Value>,
                    isolate,
                ),
                {
                    String16::construct_from_str(t.p(), c"console".as_ptr());
                    t.live()
                },
                generate_preview,
            )
        }
    }

    pub unsafe fn origin(this: *const Self) -> V8MessageOrigin { (*this).m_origin }

    pub unsafe fn type_(this: *const Self) -> ConsoleAPIType { (*this).m_type }

    pub unsafe fn create_for_console_api(
        v8_context: Local<Context>,
        context_id: i32,
        group_id: i32,
        inspector: *mut V8InspectorImpl,
        timestamp: f64,
        type_: ConsoleAPIType,
        arguments: SpanValue,
        console_context: *const String16,
        mut stack_trace: UniquePtrV8StackTraceImpl,
    ) -> UniquePtrV8ConsoleMessage {
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let isolate = Isolate::get_current();
        let mut message: UniquePtrV8ConsoleMessage = {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            String16::construct(t.p());
            Self::construct(p, V8MessageOrigin::Console, timestamp, t.live());
            UniquePtrV8ConsoleMessage::with_p(p)
        };
        let _message = rt::guard(&raw mut message);
        if stack_trace.to_bool()
            && !{
                let object = stack_trace.arrow() as *const V8StackTraceImpl;
                V8StackTraceImpl::is_empty(object)
            }
        {
            {
                let mut t = rt::room!(StringView);
                rt::temp!(t_2, String16);
                to_string16(t_2.p(), {
                    let object = stack_trace.arrow() as *const V8StackTraceImpl;
                    t = V8StackTraceImpl::top_source_url(object);
                    &raw const t
                });
                let a = t_2.live();
                String16::assign_move(&raw mut (*message.arrow()).m_url, a);
            }
            let object = stack_trace.arrow() as *const V8StackTraceImpl;
            (*message.arrow()).m_line_number = V8StackTraceImpl::top_line_number(object) as u32;
            let object_2 = stack_trace.arrow() as *const V8StackTraceImpl;
            (*message.arrow()).m_column_number = V8StackTraceImpl::top_column_number(object_2) as u32;
        }
        <shared_ptr<V8StackTraceImpl>>::assign_unique_ptr::<UniquePtrV8StackTraceImpl, default_delete<V8StackTraceImpl>>(
            &raw mut (*message.arrow()).m_stack_trace,
            &raw mut stack_trace,
        );
        String16::assign(&raw mut (*message.arrow()).m_console_context, console_context);
        (*message.arrow()).m_type = type_;
        (*message.arrow()).m_context_id = context_id;
        for arg in rt::values(arguments.begin().__i, arguments.end().__i) {
            rt::scoped!(
                shared_ptr<Global<Value>>,
                argument =
                    make_shared_0_2::<*mut Isolate, Local<Value>, Global<Value>, *mut *mut Isolate, *mut Local<Value>>(
                        isolate, arg
                    )
            );
            PersistentBase::<Value>::annotate_strong_retainer(
                argument.arrow() as *mut PersistentBase<Value>,
                GLOBAL_CONSOLE_MESSAGE_HANDLE_LABEL.p() as *const i8,
            );
            VectorValueGlobalSharedPtrAllocator::push_back_7(
                &raw mut (*message.arrow()).m_arguments,
                &raw const argument,
            );
            let v = estimated_value_size(isolate, arg);
            let p = &raw mut (*message.arrow()).m_v8_size;
            *p = (*p).wrapping_add(v);
        }
        let mut sep = false;
        for arg in rt::values(arguments.begin().__i, arguments.end().__i) {
            if Isolate::is_execution_terminating(isolate) {
                break;
            }
            if sep {
                {
                    rt::temp!(t, String16);
                    String16::construct_from_str(t.p(), c" ".as_ptr());
                    let a = t.live() as *const String16;
                    String16::add_assign(&raw mut (*message.arrow()).m_message, a);
                }
            } else {
                sep = true;
            }
            {
                rt::temp!(t, String16);
                V8ValueStringBuilder::to_string_with_value(t.p(), arg, v8_context);
                let a = t.live() as *const String16;
                String16::add_assign(&raw mut (*message.arrow()).m_message, a);
            }
        }
        let mut client_level = Isolate::MESSAGE_INFO;
        if matches!(type_, ConsoleAPIType::Debug | ConsoleAPIType::Count | ConsoleAPIType::TimeEnd) {
            client_level = Isolate::MESSAGE_DEBUG;
        } else if matches!(type_, ConsoleAPIType::Error | ConsoleAPIType::Assert) {
            client_level = Isolate::MESSAGE_ERROR;
        } else if matches!(type_, ConsoleAPIType::Warning) {
            client_level = Isolate::MESSAGE_WARNING;
        } else if matches!(type_, ConsoleAPIType::Info) {
            client_level = Isolate::MESSAGE_INFO;
        } else if matches!(type_, ConsoleAPIType::Log) {
            client_level = Isolate::MESSAGE_LOG;
        }
        if !matches!(type_, ConsoleAPIType::Clear) {
            let object = V8InspectorImpl::client(inspector);
            ((**(object as *const *const V8InspectorClientVtable)).console_api_message_2)(
                object,
                group_id,
                context_id,
                client_level,
                &to_string_view(&raw const (*message.arrow()).m_message),
                &to_string_view(&raw const (*message.arrow()).m_url),
                (*message.arrow()).m_line_number,
                (*message.arrow()).m_column_number,
                (*message.arrow()).m_stack_trace.get() as *mut V8StackTrace,
            );
        }
        core::mem::forget(_message);
        message
    }

    pub unsafe fn create_for_exception(
        timestamp: f64,
        detailed_message: *const String16,
        url: *const String16,
        line_number: u32,
        column_number: u32,
        mut stack_trace: UniquePtrV8StackTraceImpl,
        script_id: i32,
        isolate: *mut Isolate,
        message: *const String16,
        context_id: i32,
        exception: Local<Value>,
        exception_id: u32,
    ) -> UniquePtrV8ConsoleMessage {
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, V8MessageOrigin::Exception, timestamp, message);
        let mut console_message = UniquePtrV8ConsoleMessage::with_p(p);
        let _console_message = rt::guard(&raw mut console_message);
        Self::set_location(
            console_message.arrow(),
            url,
            line_number,
            column_number,
            UniquePtrV8StackTraceImpl::new_move(&raw mut stack_trace),
            script_id,
        );
        (*console_message.arrow()).m_exception_id = exception_id;
        String16::assign(&raw mut (*console_message.arrow()).m_detailed_message, detailed_message);
        if context_id != 0 && !exception.base.base.is_empty() {
            (*console_message.arrow()).m_context_id = context_id;
            VectorValueGlobalSharedPtrAllocator::push_back_move(
                &raw mut (*console_message.arrow()).m_arguments,
                &mut rt::scoped(make_shared_0_2::<
                    *mut Isolate,
                    Local<Value>,
                    Global<Value>,
                    *mut *mut Isolate,
                    *mut Local<Value>,
                >(isolate, exception))
                .0,
            );
            let v = estimated_value_size(isolate, exception);
            let p_2 = &raw mut (*console_message.arrow()).m_v8_size;
            *p_2 = (*p_2).wrapping_add(v);
        }
        core::mem::forget(_console_message);
        console_message
    }

    pub unsafe fn create_for_revoked_exception(
        timestamp: f64,
        message_text: *const String16,
        revoked_exception_id: u32,
    ) -> UniquePtrV8ConsoleMessage {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, V8MessageOrigin::RevokedException, timestamp, message_text);
        let mut message = UniquePtrV8ConsoleMessage::with_p(p);
        let _message = rt::guard(&raw mut message);
        (*message.arrow()).m_revoked_exception_id = revoked_exception_id;
        core::mem::forget(_message);
        message
    }

    pub unsafe fn context_destroyed(this: *mut Self, context_id: i32) {
        if context_id != (*this).m_context_id {
            return;
        }
        (*this).m_context_id = 0;
        if String16::is_empty(&raw const (*this).m_message) {
            {
                rt::temp!(t, String16);
                String16::construct_from_str(t.p(), c"<message collected>".as_ptr());
                String16::assign_move(&raw mut (*this).m_message, t.live());
            }
        }
        VectorValueGlobalSharedPtrAllocator::clear_2(&raw mut (*this).m_arguments);
        (*this).m_v8_size = 0;
    }
}

impl V8ConsoleMessageStorage {
    // ------------------------ V8ConsoleMessageStorage
    // ----------------------------

    pub unsafe fn construct(this: *mut Self, inspector: *mut V8InspectorImpl, context_group_id: i32, id: usize) {
        (*this).m_inspector = inspector;
        (*this).m_context_group_id = context_group_id;
        (*this).m_id = id;
        (*this).m_estimated_size = 0;
        (*this).m_messages = deque::<UniquePtrV8ConsoleMessage>::new();
        MapPerContextData::construct(&raw mut (*this).m_data);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::clear(this);
        MapPerContextData::destroy::<TreeNodePerContextData, ()>(&raw mut (*this).m_data);
        deque::<UniquePtrV8ConsoleMessage>::destroy_v8_console_message(&raw mut (*this).m_messages);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for V8ConsoleMessageStorage {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { V8ConsoleMessageStorage::destroy(this) }
}

pub unsafe fn trace_v8_console_message_event(origin: V8MessageOrigin, type_: ConsoleAPIType) {
    // Change in this function requires adjustment of Catapult/Telemetry metric
    // tracing/tracing/metrics/console_error_metric.html.
    // See https://crbug.com/880432
}

impl V8ConsoleMessageStorage {
    pub unsafe fn add_message(this: *mut Self, mut message: UniquePtrV8ConsoleMessage) {
        let _message = rt::guard(&raw mut message);
        let context_group_id = (*this).m_context_group_id;
        let inspector = (*this).m_inspector;
        // Capture our own id before any reentrant code can run (see
        // forEachSession() below).
        let current_id = Self::id(this);
        if matches!(V8ConsoleMessage::type_(message.arrow()), ConsoleAPIType::Clear) {
            Self::clear(this);
        }
        trace_v8_console_message_event(
            V8ConsoleMessage::origin(message.arrow()),
            V8ConsoleMessage::type_(message.arrow()),
        );
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<AddMessageClosure>(
                t.p(),
                AddMessageClosure { message: &raw mut message },
            );
            V8InspectorImpl::for_each_session(inspector, context_group_id, t.live());
        }
        let inspector_storage = V8InspectorImpl::console_message_storage(inspector, context_group_id);
        if inspector_storage.is_null() || Self::id(inspector_storage) != current_id {
            return;
        }
        // Notifying the sessions above can run arbitrary JavaScript (i.e. custom
        // formatters when generating previews for the message arguments), which
        // might destroy the context that the message belongs to. In that case
        // contextDestroyed() was already called on this storage, but since the
        // message is not yet in m_messages, its arguments were not released, and
        // would keep objects from the destroyed context alive. So we release them
        // here, just like contextDestroyed() would have done.
        let context_id = V8ConsoleMessage::context_id(message.arrow());
        if context_id != 0 && V8InspectorImpl::context_group_id_i32(inspector, context_id) != context_group_id {
            V8ConsoleMessage::context_destroyed(message.arrow(), context_id);
        }
        if deque::<UniquePtrV8ConsoleMessage>::size(&raw const (*this).m_messages) == MAX_CONSOLE_MESSAGE_COUNT as usize
        {
            (*this).m_estimated_size = (*this).m_estimated_size.wrapping_sub(V8ConsoleMessage::estimated_size(
                (*deque::<UniquePtrV8ConsoleMessage>::front::<64>(&raw mut (*this).m_messages)).arrow(),
            ));
            deque::<UniquePtrV8ConsoleMessage>::pop_front_v8_console_message(&raw mut (*this).m_messages);
        }
        while (*this).m_estimated_size.wrapping_add(V8ConsoleMessage::estimated_size(message.arrow()))
            > MAX_CONSOLE_MESSAGE_V8_SIZE
            && !deque::<UniquePtrV8ConsoleMessage>::empty(&raw const (*this).m_messages)
        {
            (*this).m_estimated_size = (*this).m_estimated_size.wrapping_sub(V8ConsoleMessage::estimated_size(
                (*deque::<UniquePtrV8ConsoleMessage>::front::<64>(&raw mut (*this).m_messages)).arrow(),
            ));
            deque::<UniquePtrV8ConsoleMessage>::pop_front_v8_console_message(&raw mut (*this).m_messages);
        }
        deque::<UniquePtrV8ConsoleMessage>::push_back_move_move::<64>(&raw mut (*this).m_messages, &raw mut message);
        (*this).m_estimated_size = (*this).m_estimated_size.wrapping_add(V8ConsoleMessage::estimated_size(
            (*deque::<UniquePtrV8ConsoleMessage>::back::<64>(&raw mut (*this).m_messages)).arrow(),
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddMessageClosure {
    pub message: *mut UniquePtrV8ConsoleMessage,
}

impl AddMessageClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        if matches!(V8ConsoleMessage::origin((*(*this).message).arrow()), V8MessageOrigin::Console) {
            V8ConsoleAgentImpl::message_added(V8InspectorSessionImpl::console_agent(session), (*(*this).message).get());
        }
        V8RuntimeAgentImpl::message_added(V8InspectorSessionImpl::runtime_agent(session), (*(*this).message).get());
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for AddMessageClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) { AddMessageClosure::call(this, session) }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn clear(this: *mut Self) {
        deque::<UniquePtrV8ConsoleMessage>::clear_v8_console_message(&raw mut (*this).m_messages);
        (*this).m_estimated_size = 0;
        {
            rt::temp!(t, function<*const __policy_storage, *mut V8InspectorSessionImpl>);
            V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_context_group_id, {
                function::<*const __policy_storage, *mut V8InspectorSessionImpl>::construct::<ClearClosure>(
                    t.p(),
                    ClearClosure { _empty: 0 },
                );
                t.live()
            });
        }
        let mut begin = MapPerContextData::begin(&raw mut (*this).m_data);
        let end = MapPerContextData::end(&raw mut (*this).m_data);
        while ne::<i32, V8ConsoleMessageStoragePerContextData, TreeNodePerContextData>(begin, end) {
            let data = __map_iterator::<TreeIteratorPerContextData>::deref(&raw const begin);
            MapI32I32PairPairAllocator::clear_3(&raw mut (*data).second.m_counters);
            SetString16::clear::<__tree_node<String16, String16>>(
                &raw mut (*data).second.m_reported_deprecation_messages,
            );
            __map_iterator::<TreeIteratorPerContextData>::inc(&raw mut begin);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClearClosure {
    pub _empty: u8,
}

impl ClearClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"console".as_ptr());
            V8InspectorSessionImpl::release_object_group_string16(session, t.live());
        }
    }
}

impl Call<*mut V8InspectorSessionImpl, ()> for ClearClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, session: *mut V8InspectorSessionImpl) { ClearClosure::call(this, session) }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn should_report_deprecation_message(this: *mut Self, context_id: i32, method: *const String16) -> bool {
        let reported_deprecation_messages =
            &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id))
                .m_reported_deprecation_messages;
        let it = SetString16::find::<
            __tree_node<String16, String16>,
            LessVoid,
            __lazy_synth_three_way_comparator<LessVoid, String16>,
        >(reported_deprecation_messages, method);
        if ne_tree_const_iterator::<String16, __tree_node<String16, String16>>(
            it,
            SetString16::end(reported_deprecation_messages),
        ) {
            return false;
        }
        SetString16::insert_tree_const_iterator_string16(reported_deprecation_messages, it, method);
        true
    }

    pub unsafe fn count(this: *mut Self, context_id: i32, console_context_id: i32, label: *const String16) -> i32 {
        rt::temp!(t, pair<i32, String16>);
        let p = MapI32I32PairPairAllocator::index_move_2(
            &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id)).m_counters,
            {
                pair::<i32, String16>::construct_with_u1_2::<*const String16, 0>(t.p(), console_context_id, label);
                t.live()
            },
        );
        *p = (*p).wrapping_add(1);
        *p
    }

    pub unsafe fn count_reset(
        this: *mut Self,
        context_id: i32,
        console_context_id: i32,
        label: *const String16,
    ) -> bool {
        let counters = &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id)).m_counters;
        let it: __map_iterator<TreeIteratorI32I32PairValueType> = {
            rt::temp!(t, pair<i32, String16>);
            pair::<i32, String16>::construct_with_u1_2::<*const String16, 0>(t.p(), console_context_id, label);
            MapI32I32PairPairAllocator::find(counters, t.live())
        };
        if eq::<pair<i32, String16>, i32, __tree_node<ValueTypeI32I32, PairI32PairConstI32String16>>(
            it,
            MapI32I32PairPairAllocator::end(counters),
        ) {
            return false;
        }
        MapI32I32PairPairAllocator::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(counters, it);
        true
    }

    pub unsafe fn time(this: *mut Self, context_id: i32, console_context_id: i32, label: *const String16) -> bool {
        rt::temp!(t, pair<i32, String16>);
        MapF64::try_emplace_move(
            &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id)).m_timers,
            {
                pair::<i32, String16>::construct_with_u1_2::<*const String16, 0>(t.p(), console_context_id, label);
                t.live()
            },
            &mut {
                let object = V8InspectorImpl::client((*this).m_inspector);
                ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
            },
        )
        .second
    }

    pub unsafe fn time_log(
        this: *mut Self,
        context_id: i32,
        console_context_id: i32,
        label: *const String16,
    ) -> optional<f64> {
        let timers = &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id)).m_timers;
        let it: __map_iterator<TreeIteratorF64_2> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref::<i32, String16, *const String16>(t.p(), console_context_id, label);
            MapF64::find(timers, t.live())
        };
        if eq::<pair<i32, String16>, f64, __tree_node<ValueTypeF64, PairI32PairConstF64>>(it, MapF64::end(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        optional::from_v(
            ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
                - (*__map_iterator::<TreeIteratorF64_2>::arrow(&raw const it)).second,
        )
    }

    pub unsafe fn time_end(
        this: *mut Self,
        context_id: i32,
        console_context_id: i32,
        label: *const String16,
    ) -> optional<f64> {
        let timers = &raw mut (*MapPerContextData::index(&raw mut (*this).m_data, &raw const context_id)).m_timers;
        let it: __map_iterator<TreeIteratorF64_2> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref::<i32, String16, *const String16>(t.p(), console_context_id, label);
            MapF64::find(timers, t.live())
        };
        if eq::<pair<i32, String16>, f64, __tree_node<ValueTypeF64, PairI32PairConstF64>>(it, MapF64::end(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        let result: f64 = ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
            - (*__map_iterator::<TreeIteratorF64_2>::arrow(&raw const it)).second;
        MapF64::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(timers, it);
        optional::from_v(result)
    }

    pub unsafe fn context_destroyed(this: *mut Self, context_id: i32) {
        (*this).m_estimated_size = 0;
        let mut i: usize = 0;
        while i < deque::<UniquePtrV8ConsoleMessage>::size(&raw const (*this).m_messages) {
            V8ConsoleMessage::context_destroyed(
                (*deque::<UniquePtrV8ConsoleMessage>::index::<64>(&raw mut (*this).m_messages, i)).arrow(),
                context_id,
            );
            (*this).m_estimated_size = (*this).m_estimated_size.wrapping_add(V8ConsoleMessage::estimated_size(
                (*deque::<UniquePtrV8ConsoleMessage>::index::<64>(&raw mut (*this).m_messages, i)).arrow(),
            ));
            i += 1;
        }
        let it = MapPerContextData::find(&raw mut (*this).m_data, &raw const context_id);
        if ne::<i32, V8ConsoleMessageStoragePerContextData, TreeNodePerContextData>(
            it,
            MapPerContextData::end(&raw mut (*this).m_data),
        ) {
            MapPerContextData::erase_k_2(&raw mut (*this).m_data, &raw const context_id);
        }
    }
}
