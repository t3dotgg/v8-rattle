// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h

use crate::gen_::src::inspector::protocol::{Protocol, Runtime};
use crate::gen_::src::inspector::protocol::Console::{
    CONSOLE_API, ConsoleMessage, ConsoleMessageBuilder, Frontend, LEVEL_ENUM_DEBUG, LEVEL_ENUM_ERROR, LEVEL_ENUM_INFO,
    LEVEL_ENUM_LOG, LEVEL_ENUM_WARNING,
};
use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    ASSERT, CLEAR, COUNT, DEBUG, DIR, DIRXML, END_GROUP, ERROR, ExceptionDetails, INFO, LOG,
    REMOTE_OBJECT_TYPE_ENUM_STRING, RemoteObject, RemoteObjectBuilder, START_GROUP, START_GROUP_COLLAPSED, StackTrace,
    TABLE, TIME_END, TRACE, WARNING,
};
use crate::include::v8_container::Array;
use crate::include::v8_context::Context;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::V8StackFrame;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, LocalVector, MaybeLocal};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{BigInt, Boolean, Number, String, Symbol};
use crate::include::v8_value::Value;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::map::{MapF64, MapI32I32Pair, MapPerContextData, __map_iterator, eq, ne};
use crate::lib::memory::{allocator, default_delete, make_shared_with_2_args, make_unique, shared_ptr, unique_ptr};
use crate::lib::optional::{NULLOPT, OptionalString16, optional_2};
use crate::lib::set::SetString16;
use crate::lib::span::span;
use crate::lib::tree::{TreeIteratorF64, __tree_node, ne_tree_const_iterator};
use crate::lib::utility::{make_pair_2, pair};
use crate::lib::vector::{VectorRemoteObject, VectorValueGlobal, vector};
use crate::src::base::logging::unreachable;
use crate::src::debug::debug_interface::{PostponeInterruptsScope, estimated_value_size, get_script_origin};
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{to_protocol_string, to_string16, to_string_view};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_inspector_session_impl::V8InspectorSessionImpl;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImpl;
use rt::{Place as _, Ptr, Text as _};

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
    pub m_arguments: VectorValueGlobal,
    pub m_detailed_message: String16,
    pub m_console_context: String16,
}

impl V8ConsoleMessage {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().m_origin = other.m_origin;
        self.m().m_timestamp = other.m_timestamp;
        self.m().m_message = String16::new_copy(other.m_message.p());
        self.m().m_url = String16::new_copy(other.m_url.p());
        self.m().m_line_number = other.m_line_number;
        self.m().m_column_number = other.m_column_number;
        self.m().m_stack_trace = shared_ptr::new_copy(other.m_stack_trace);
        self.m().m_script_id = other.m_script_id;
        self.m().m_context_id = other.m_context_id;
        self.m().m_type = other.m_type;
        self.m().m_exception_id = other.m_exception_id;
        self.m().m_revoked_exception_id = other.m_revoked_exception_id;
        self.m().m_v8_size = other.m_v8_size;
        self.m().m_arguments = VectorValueGlobal::new_copy_vector_3(other.m_arguments.p());
        self.m().m_detailed_message = String16::new_copy(other.m_detailed_message.p());
        self.m().m_console_context = String16::new_copy(other.m_console_context.p());
    }

    #[inline]
    pub unsafe fn context_id(&self) -> i32 { self.m_context_id }

    #[inline]
    pub unsafe fn estimated_size(&self) -> i32 {
        self.m_v8_size.wrapping_add(self.m_message.length().wrapping_mul(size_of::<u16>()) as i32)
    }
}

impl rt::Destroy for V8ConsoleMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ConsoleMessage) { V8ConsoleMessage::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStorage {
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_context_group_id: i32,
    pub m_id: usize,
    pub m_estimated_size: i32,
    pub m_messages: deque<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>,
    pub m_data: MapPerContextData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleMessageStoragePerContextData {
    pub m_reported_deprecation_messages: SetString16,
    /// Corresponds to https://console.spec.whatwg.org/#count-map
    pub m_counters: MapI32I32Pair,
    /// Corresponds to https://console.spec.whatwg.org/#timer-table
    pub m_timers: MapF64,
}

impl V8ConsoleMessageStorage {
    /// A monotonically increasing id assigned by V8InspectorImpl when this
    /// storage instance was created.
    #[inline]
    pub unsafe fn id(&self) -> usize { self.m_id }

    #[inline]
    pub unsafe fn messages(&self) -> Ptr<deque<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>> {
        self.m_messages.p()
    }
}

impl V8ConsoleMessageStoragePerContextData {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m_reported_deprecation_messages.construct();
        self.m_counters.construct();
        self.m_timers.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_timers.destroy();
        self.m_counters.destroy();
        self.m_reported_deprecation_messages.destroy_3();
    }
}

pub unsafe fn console_api_type_value(ret: Ptr<String16>, type_: ConsoleAPIType) {
    match type_ {
        ConsoleAPIType::Log => {
            ret.construct_from_str(*LOG.p());
        }
        ConsoleAPIType::Debug => {
            ret.construct_from_str(*DEBUG.p());
        }
        ConsoleAPIType::Info => {
            ret.construct_from_str(*INFO.p());
        }
        ConsoleAPIType::Error => {
            ret.construct_from_str(*ERROR.p());
        }
        ConsoleAPIType::Warning => {
            ret.construct_from_str(*WARNING.p());
        }
        ConsoleAPIType::Clear => {
            ret.construct_from_str(*CLEAR.p());
        }
        ConsoleAPIType::Dir => {
            ret.construct_from_str(*DIR.p());
        }
        ConsoleAPIType::DirXML => {
            ret.construct_from_str(*DIRXML.p());
        }
        ConsoleAPIType::Table => {
            ret.construct_from_str(*TABLE.p());
        }
        ConsoleAPIType::Trace => {
            ret.construct_from_str(*TRACE.p());
        }
        ConsoleAPIType::StartGroup => {
            ret.construct_from_str(*START_GROUP.p());
        }
        ConsoleAPIType::StartGroupCollapsed => {
            ret.construct_from_str(*START_GROUP_COLLAPSED.p());
        }
        ConsoleAPIType::EndGroup => {
            ret.construct_from_str(*END_GROUP.p());
        }
        ConsoleAPIType::Assert => {
            ret.construct_from_str(*ASSERT.p());
        }
        ConsoleAPIType::TimeEnd => {
            ret.construct_from_str(*TIME_END.p());
        }
        ConsoleAPIType::Count => {
            ret.construct_from_str(*COUNT.p());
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
    pub m_isolate: Ptr<Isolate>,
    pub m_builder: String16Builder,
    pub m_visited_arrays: LocalVector<Array>,
    pub m_try_catch: TryCatch,
    pub m_context: Local<Context>,
}

impl V8ValueStringBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m_try_catch.destroy();
        self.m_visited_arrays.destroy();
        self.m_builder.destroy();
    }
}

pub type V8ValueStringBuilderEnum = u32;
impl V8ValueStringBuilder {
    pub const IGNORE_NULL: V8ValueStringBuilderEnum = 1 << 0;
    pub const IGNORE_UNDEFINED: V8ValueStringBuilderEnum = 1 << 1;

    #[inline]
    pub unsafe fn to_string_with_value(ret: Ptr<String16>, value: Local<Value>, context: Local<Context>) {
        rt::object!(builder = Self::construct(context));
        if !builder.append_value(value, 0) {
            *ret.m() = String16::new();
            return;
        }
        builder.to_string(ret);
    }

    #[inline]
    pub unsafe fn construct(&self, context: Local<Context>) {
        self.m().m_array_limit = MAX_ARRAY_ITEMS_LIMIT;
        self.m().m_isolate = Isolate::get_current();
        self.m_builder.construct();
        self.m().m_visited_arrays = LocalVector::<Array>::new(Isolate::get_current());
        self.m_try_catch.construct(Isolate::get_current());
        self.m().m_context = context;
    }

    #[inline]
    pub unsafe fn append_value(&self, mut value: Local<Value>, ignore_options: u32) -> bool {
        if value.base.is_empty() {
            return true;
        }
        if (ignore_options & Self::IGNORE_NULL) != 0 && (*value.arrow()).is_null() {
            return true;
        }
        if (ignore_options & Self::IGNORE_UNDEFINED) != 0 && value.is_undefined() {
            return true;
        }
        if value.is_bigint_object() {
            value = Local::<Value>::from_local_bigint(value.as_bigint_object().value_of());
        } else if value.is_boolean_object() {
            value =
                Local::<Value>::from_local_boolean(Boolean::make(self.m_isolate, value.as_boolean_object().value_of()));
        } else if value.is_number_object() {
            value = Local::<Value>::from_local_number(Number::make_f64(
                self.m_isolate,
                value.as_number_object().value_of(),
            ));
        } else if value.is_string_object() {
            value = Local::<Value>::from_local(value.as_string_object().value_of());
        } else if value.is_symbol_object() {
            value = Local::<Value>::from_local_symbol(value.as_symbol_object().value_of());
        }
        if value.is_string() {
            return self.append_string(value.as_string());
        }
        if value.is_bigint() {
            return self.append_bigint(value.as_bigint());
        }
        if value.is_symbol() {
            return self.append_symbol(value.as_symbol());
        }
        if value.is_array() {
            return self.append(value.as_array_());
        }
        if value.is_proxy() {
            {
                rt::object!(t = String16::construct_from_str(c"[object Proxy]".p()));
                self.m_builder.append(t);
            }
            return true;
        }
        if value.is_object()
            && !value.is_date()
            && !value.is_function()
            && !value.is_native_error()
            && !value.is_regexp()
        {
            let object = value.as_();
            let mut string_value = Local::<String>::new();
            if object.object_proto_to_string(self.m_context).to_local(string_value.p()) {
                return self.append_string(string_value);
            }
            if self.m_try_catch.has_terminated() {
                return false;
            }
        }
        let mut string_value = Local::<String>::new();
        if !value.to_string(self.m_context).to_local(string_value.p()) {
            return false;
        }
        self.append_string(string_value)
    }

    #[inline]
    pub unsafe fn append(&self, array: Local<Array>) -> bool {
        let begin = self.m_visited_arrays.begin();
        let end = self.m_visited_arrays.end();
        while !begin.eq(end.p()) {
            let it = begin.deref();
            if (*it).eq(array.p()) {
                return true;
            }
            begin.inc();
        }
        let length = array.length();
        if length > self.m_array_limit {
            return false;
        }
        if self.m_visited_arrays.size() > MAX_STACK_DEPTH_LIMIT as usize {
            return false;
        }
        let mut result = true;
        self.m().m_array_limit = self.m_array_limit.wrapping_sub(length);
        self.m_visited_arrays.push_back(array);
        for i in 0..length {
            if i != 0 {
                self.m_builder.append_i8(b',' as i8);
            }
            let mut value = Local::<Value>::new();
            if !array.get_u32(self.m_context, i).to_local(value.p()) {
                if self.m_try_catch.has_terminated() {
                    result = false;
                    break;
                }
                continue;
            }
            if !self.append_value(value, Self::IGNORE_NULL | Self::IGNORE_UNDEFINED)
                || self.m_try_catch.has_terminated()
            {
                result = false;
                break;
            }
        }
        self.m_visited_arrays.pop_back();
        result
    }

    #[inline]
    pub unsafe fn append_symbol(&self, symbol: Local<Symbol>) -> bool {
        {
            rt::object!(t = String16::construct_from_str(c"Symbol(".p()));
            self.m_builder.append(t);
        }
        let result = self.append_value(symbol.description(self.m_isolate), Self::IGNORE_UNDEFINED);
        self.m_builder.append_i8(b')' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_bigint(&self, bigint: Local<BigInt>) -> bool {
        let mut bigint_string = Local::<String>::new();
        if !bigint.to_string(self.m_context).to_local(bigint_string.p()) {
            return false;
        }
        let result = self.append_string(bigint_string);
        if self.m_try_catch.has_caught() {
            return false;
        }
        self.m_builder.append_i8(b'n' as i8);
        result
    }

    #[inline]
    pub unsafe fn append_string(&self, string: Local<String>) -> bool {
        if self.m_try_catch.has_caught() {
            return false;
        }
        if !string.base.is_empty() {
            rt::object!(String16, t = to_protocol_string(self.m_isolate, string));
            self.m_builder.append(t);
        }
        true
    }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<String16>) {
        if self.m_try_catch.has_caught() {
            *ret.m() = String16::new();
            return;
        }
        self.m_builder.to_string(ret);
    }
}

impl rt::Destroy for V8ValueStringBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8ValueStringBuilder) { V8ValueStringBuilder::destroy(&*this) }
}

impl V8ConsoleMessage {
    pub unsafe fn construct(&self, origin: V8MessageOrigin, timestamp: f64, message: Ptr<String16>) {
        self.m().m_origin = origin;
        self.m().m_timestamp = timestamp;
        self.m().m_message = String16::new_copy(message);
        self.m().m_url = String16::new();
        self.m().m_line_number = 0;
        self.m().m_column_number = 0;
        self.m().m_stack_trace = <shared_ptr<V8StackTraceImpl>>::new();
        self.m().m_script_id = 0;
        self.m().m_context_id = 0;
        self.m().m_type = ConsoleAPIType::Log;
        self.m().m_exception_id = 0;
        self.m().m_revoked_exception_id = 0;
        self.m().m_v8_size = 0;
        self.m().m_arguments = VectorValueGlobal::new();
        self.m().m_detailed_message = String16::new();
        self.m().m_console_context = String16::new();
    }

    pub unsafe fn destroy(&self) {
        self.m_console_context.destroy();
        self.m_detailed_message.destroy();
        self.m_arguments.destroy_2();
        self.m_stack_trace.destroy();
        self.m_url.destroy();
        self.m_message.destroy();
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_location(
        &self,
        url: Ptr<String16>,
        line_number: u32,
        column_number: u32,
        mut stack_trace: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
        script_id: i32,
    ) {
        let _stack_trace = rt::guard(stack_trace.p());
        let data_uri_prefix = c"data:".p();
        if {
            rt::object!(String16, t = url.substring(0, rt::strlen(data_uri_prefix)));
            rt::temp!(t_2, String16);
            (*t).eq({
                t_2.p().construct_from_str(data_uri_prefix);
                t_2.live()
            })
        } {
            self.m_url.assign_move(Ptr::to(&mut rt::scoped(String16::new()).0));
        } else {
            self.m_url.assign(url);
        }
        self.m().m_line_number = line_number;
        self.m().m_column_number = column_number;
        self.m_stack_trace.assign_unique_ptr::<default_delete<V8StackTraceImpl>, _>(stack_trace.p());
        self.m().m_script_id = script_id;
        if self.m_script_id == 0 && self.m_stack_trace.to_bool() && {
            rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
            self.m_stack_trace.frames(t.p());
            !t.live().empty()
        } {
            rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
            self.m_stack_trace.frames(t.p());
            self.m().m_script_id = t.live().index_mut(0).script_id;
        }
    }

    pub unsafe fn report_to_frontend(&self, frontend: Ptr<Frontend>) {
        rt::dcheck!(matches!(self.m_origin, V8MessageOrigin::Console));
        rt::object!(level_ = String16::construct_from_str(*LEVEL_ENUM_LOG.p()));
        if matches!(self.m_type, ConsoleAPIType::Debug | ConsoleAPIType::Count | ConsoleAPIType::TimeEnd) {
            rt::object!(t = String16::construct_from_str(*LEVEL_ENUM_DEBUG.p()));
            level_.assign_move(t);
        } else if matches!(self.m_type, ConsoleAPIType::Error | ConsoleAPIType::Assert) {
            rt::object!(t = String16::construct_from_str(*LEVEL_ENUM_ERROR.p()));
            level_.assign_move(t);
        } else if matches!(self.m_type, ConsoleAPIType::Warning) {
            rt::object!(t = String16::construct_from_str(*LEVEL_ENUM_WARNING.p()));
            level_.assign_move(t);
        } else if matches!(self.m_type, ConsoleAPIType::Info) {
            rt::object!(t = String16::construct_from_str(*LEVEL_ENUM_INFO.p()));
            level_.assign_move(t);
        }
        rt::scoped!(unique_ptr<ConsoleMessage, default_delete<ConsoleMessage>>, result = {
            rt::scoped!(ConsoleMessageBuilder<0>, t = ConsoleMessage::create());
            rt::temp!(t_2, String16);
            t.set_source({
                t_2.p().construct_from_str(*CONSOLE_API.p());
                t_2.live()
            }).set_level(level_).set_text(self.m_message.p()).build()
        });
        if self.m_line_number != 0 {
            result.set_line(self.m_line_number as i32);
        }
        if self.m_column_number != 0 {
            result.set_column(self.m_column_number as i32);
        }
        if !self.m_url.is_empty() {
            result.set_url(self.m_url.p());
        }
        frontend.message_added(unique_ptr::new_move(result.p()));
    }

    pub unsafe fn wrap_arguments(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        generate_preview: bool,
    ) -> unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>> {
        let inspector = session.inspector();
        let context_group_id = session.context_group_id();
        let context_id = self.m_context_id;
        if self.m_arguments.empty() || context_id == 0 {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context = inspector.get_context_with_context_id(context_group_id, context_id)
        );
        if !inspected_context.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let isolate = inspected_context.isolate();
        // Wrapping the arguments can run JavaScript (i.e. getters while building
        // previews or custom formatters), which might terminate execution. Don't
        // call into V8 anymore in that case, since the next V8 API call would clear
        // the pending termination exception.
        if isolate.is_execution_terminating() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let _handles = rt::scoped(HandleScope::new(isolate));
        let context = inspected_context.context();
        rt::scoped!(unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>, args = make_unique::<_, unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>>(VectorRemoteObject::new()));
        let value = PersistentBase::<Value>::get(&self.m_arguments.index(0), isolate);
        if value.is_object() && matches!(self.m_type, ConsoleAPIType::Table) && generate_preview {
            let mut columns = MaybeLocal::<Array>::new();
            if self.m_arguments.size() > 1 {
                let second_argument = PersistentBase::<Value>::get(&self.m_arguments.index(1), isolate);
                if second_argument.is_array() {
                    columns = MaybeLocal::from_local(second_argument.as_array_());
                } else if second_argument.is_string() {
                    rt::object!(try_catch = TryCatch::construct(isolate));
                    let array = Array::make(isolate, 0);
                    if array.set_u32(context, 0, second_argument).is_just() {
                        columns = MaybeLocal::from_local(array);
                    }
                    if try_catch.has_terminated() {
                        return unique_ptr::from_ptrrtcvoid(Ptr::null());
                    }
                }
            }
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped = session.wrap_table(context, value.as_(), columns));
            inspected_context.assign_move(Ptr::to(
                &mut rt::scoped(inspector.get_context_with_context_id(context_group_id, context_id)).0,
            ));
            if !inspected_context.to_bool() {
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
            if wrapped.to_bool() {
                args.emplace_back_with_arg::<unique_ptr<RemoteObject, default_delete<RemoteObject>>, _>(wrapped.p());
            } else {
                args.assign_ptrrtcvoid(Ptr::null());
            }
        } else {
            let mut i: usize = 0;
            while i < self.m_arguments.size() {
                {
                    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, wrapped = {
                        let a = PersistentBase::<Value>::get(&self.m_arguments.index(i), isolate);
                        rt::object!(t = String16::construct_from_str(c"console".p()));
                        session.wrap_object_string16(context, a, t, generate_preview)
                    });
                    inspected_context.assign_move(Ptr::to(
                        &mut rt::scoped(inspector.get_context_with_context_id(context_group_id, context_id)).0,
                    ));
                    if !inspected_context.to_bool() {
                        return unique_ptr::from_ptrrtcvoid(Ptr::null());
                    }
                    if !wrapped.to_bool() {
                        args.assign_ptrrtcvoid(Ptr::null());
                        break;
                    }
                    args.emplace_back_with_arg::<unique_ptr<RemoteObject, default_delete<RemoteObject>>, _>(
                        wrapped.p(),
                    );
                }
                i += 1;
            }
        }
        unique_ptr::new_move(args.p())
    }

    pub unsafe fn report_to_frontend_with_session(
        &self,
        frontend: Ptr<Runtime::Frontend>,
        session: Ptr<V8InspectorSessionImpl>,
        generate_preview: bool,
    ) {
        let context_group_id = session.context_group_id();
        let inspector = session.inspector();
        // Protect against reentrant debugger calls via interrupts.
        rt::object!(no_interrupts = PostponeInterruptsScope::construct(inspector.isolate()));
        let storage = inspector.console_message_storage(context_group_id);
        if storage.is_null() {
            return;
        }
        let storage_id = storage.id();
        if matches!(self.m_origin, V8MessageOrigin::Exception) {
            let _scope = rt::scoped(HandleScope::new(inspector.isolate()));
            let maybe_script_origin = get_script_origin(inspector.isolate(), self.m_script_id);
            let is_shared_cross_origin: bool = if maybe_script_origin.to_bool() {
                maybe_script_origin.arrow_mut().options().is_shared_cross_origin()
            } else {
                false
            };
            rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, exception = if is_shared_cross_origin { self.wrap_exception(session, generate_preview) } else { unique_ptr::<RemoteObject, default_delete<RemoteObject>>::from_ptrrtcvoid(Ptr::null()) });
            let include_exception = is_shared_cross_origin && exception.to_bool();
            rt::scoped!(unique_ptr<ExceptionDetails, default_delete<ExceptionDetails>>, exception_details = Ptr::to(&mut rt::scoped(ExceptionDetails::create()).0).set_exception_id(self.m_exception_id as i32).set_text(if include_exception { self.m_message.p() } else if self.m_detailed_message.length() != 0 { self.m_detailed_message.p() } else { self.m_message.p() }).set_line_number(if self.m_line_number != 0 { self.m_line_number.wrapping_sub(1) } else { 0u32 } as i32).set_column_number(if self.m_column_number != 0 { self.m_column_number.wrapping_sub(1) } else { 0u32 } as i32).build());
            if self.m_script_id != 0 {
                rt::temp!(t, String16);
                exception_details.set_script_id({
                    String16::from_integer(t.p(), self.m_script_id);
                    t.live()
                });
            }
            if !self.m_url.is_empty() {
                exception_details.set_url(self.m_url.p());
            }
            if self.m_stack_trace.to_bool() {
                exception_details.set_stack_trace(self.m_stack_trace.build_inspector_object_impl(inspector.debugger()));
            }
            if self.m_context_id != 0 {
                exception_details.set_execution_context_id(self.m_context_id);
            }
            if include_exception {
                exception_details.set_exception(unique_ptr::new_move(exception.p()));
            }
            rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, data = self.get_associated_exception_data(inspector, session));
            if data.to_bool() {
                exception_details.set_exception_meta_data(unique_ptr::new_move(data.p()));
            }
            frontend.exception_thrown(self.m_timestamp, unique_ptr::new_move(exception_details.p()));
            return;
        }
        if matches!(self.m_origin, V8MessageOrigin::RevokedException) {
            frontend.exception_revoked(self.m_message.p(), self.m_revoked_exception_id as i32);
            return;
        }
        if matches!(self.m_origin, V8MessageOrigin::Console) {
            rt::scoped!(unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>, arguments = self.wrap_arguments(session, generate_preview));
            let inspector_storage = inspector.console_message_storage(context_group_id);
            if inspector_storage.is_null() || inspector_storage.id() != storage_id {
                return;
            }
            if !arguments.to_bool() {
                arguments.assign_move::<(), (), ()>(Ptr::to(
                    &mut rt::scoped(
                        make_unique::<_, unique_ptr<VectorRemoteObject, default_delete<VectorRemoteObject>>>(
                            VectorRemoteObject::new(),
                        ),
                    )
                    .0,
                ));
                if !self.m_message.is_empty() {
                    rt::scoped!(unique_ptr<RemoteObject, default_delete<RemoteObject>>, message_arg = {
                        rt::scoped!(RemoteObjectBuilder<0>, t = RemoteObject::create());
                        rt::temp!(t_2, String16);
                        t.set_type({
                            t_2.p().construct_from_str(*REMOTE_OBJECT_TYPE_ENUM_STRING.p());
                            t_2.live()
                        }).build()
                    });
                    message_arg.set_value(
                        unique_ptr::<Protocol::Value, default_delete<Protocol::Value>>::from_unique_ptr(Ptr::to(
                            &mut rt::scoped(StringValue::create(self.m_message.p())).0,
                        )),
                    );
                    arguments.emplace_back_with_arg::<unique_ptr<RemoteObject, default_delete<RemoteObject>>, _>(
                        message_arg.p(),
                    );
                }
            }
            rt::scoped!(OptionalString16, console_context = OptionalString16::new());
            if !self.m_console_context.is_empty() {
                console_context.assign_value(self.m_console_context.p());
            }
            rt::scoped!(unique_ptr<StackTrace, default_delete<StackTrace>>, stack_trace = unique_ptr::<StackTrace, default_delete<StackTrace>>::new());
            if self.m_stack_trace.to_bool() {
                match self.m_type {
                    ConsoleAPIType::Assert
                    | ConsoleAPIType::Error
                    | ConsoleAPIType::Trace
                    | ConsoleAPIType::Warning => {
                        stack_trace.assign_move::<(), (), ()>(Ptr::to(
                            &mut rt::scoped(self.m_stack_trace.build_inspector_object_impl(inspector.debugger())).0,
                        ));
                    }
                    _ => {
                        stack_trace.assign_move::<(), (), ()>(Ptr::to(
                            &mut rt::scoped(
                                self.m_stack_trace
                                    .build_inspector_object_impl_with_max_async_depth(inspector.debugger(), 0),
                            )
                            .0,
                        ));
                    }
                }
            }
            {
                rt::object!(String16, t = console_api_type_value(self.m_type));
                rt::temp!(t_2, OptionalString16);
                frontend.console_api_called(
                    t,
                    unique_ptr::new_move(arguments.p()),
                    self.m_context_id,
                    self.m_timestamp,
                    unique_ptr::new_move(stack_trace.p()),
                    {
                        t_2.p().construct_move(console_context.p());
                        t_2.live()
                    },
                );
            }
            return;
        }
        unreachable!()
    }

    pub unsafe fn get_associated_exception_data(
        &self,
        inspector: Ptr<V8InspectorImpl>,
        session: Ptr<V8InspectorSessionImpl>,
    ) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        if self.m_arguments.empty() || self.m_context_id == 0 {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // DCHECK_EQ(1u, m_arguments.size());
        let isolate = inspector.isolate();
        let _handles = rt::scoped(HandleScope::new(isolate));
        let maybe_exception = MaybeLocal::from_local(PersistentBase::<Value>::get(&self.m_arguments.index(0), isolate));
        let mut exception = Local::<Value>::new();
        if !maybe_exception.to_local(exception.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        inspector.get_associated_exception_data_for_protocol(exception)
    }

    pub unsafe fn wrap_exception(
        &self,
        session: Ptr<V8InspectorSessionImpl>,
        generate_preview: bool,
    ) -> unique_ptr<RemoteObject, default_delete<RemoteObject>> {
        if self.m_arguments.empty() || self.m_context_id == 0 {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // DCHECK_EQ(1u, m_arguments.size());
        rt::scoped!(
            shared_ptr<InspectedContext>,
            inspected_context =
                session.inspector().get_context_with_context_id(session.context_group_id(), self.m_context_id)
        );
        if !inspected_context.to_bool() {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let isolate = inspected_context.isolate();
        let _handles = rt::scoped(HandleScope::new(isolate));
        // TODO(dgozman): should we use different object group?
        let a = inspected_context.context();
        let a_2 = PersistentBase::<Value>::get(&self.m_arguments.index(0), isolate);
        rt::object!(t = String16::construct_from_str(c"console".p()));
        session.wrap_object_string16(a, a_2, t, generate_preview)
    }

    pub unsafe fn origin(&self) -> V8MessageOrigin { self.m_origin }

    pub unsafe fn type_(&self) -> ConsoleAPIType { self.m_type }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn create_for_console_api(
        v8_context: Local<Context>,
        context_id: i32,
        group_id: i32,
        inspector: Ptr<V8InspectorImpl>,
        timestamp: f64,
        type_: ConsoleAPIType,
        arguments: span<Local<Value>>,
        console_context: Ptr<String16>,
        mut stack_trace: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _stack_trace = rt::guard(stack_trace.p());
        let isolate = Isolate::get_current();
        let mut message: unique_ptr<Self, default_delete<Self>> = {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            rt::scoped!(String16, t = String16::new());
            p.construct(V8MessageOrigin::Console, timestamp, t.p());
            unique_ptr::<Self, default_delete<Self>>::with_ptr(p)
        };
        let _message = rt::guard(message.p());
        if stack_trace.to_bool() && !stack_trace.is_empty() {
            {
                let mut t = stack_trace.top_source_url();
                rt::object!(String16, t_2 = to_string16(t.p()));
                message.m_url.assign_move(t_2);
            }
            message.m().m_line_number = stack_trace.top_line_number() as u32;
            message.m().m_column_number = stack_trace.top_column_number() as u32;
        }
        message.m_stack_trace.assign_unique_ptr::<default_delete<V8StackTraceImpl>, _>(stack_trace.p());
        message.m_console_context.assign(console_context);
        message.m().m_type = type_;
        message.m().m_context_id = context_id;
        for arg in rt::values(arguments.begin().__i, arguments.end().__i) {
            rt::scoped!(
                shared_ptr<Global<Value>>,
                argument = make_shared_with_2_args::<Global<Value>, _, _, _, _>(isolate, arg)
            );
            argument.annotate_strong_retainer(GLOBAL_CONSOLE_MESSAGE_HANDLE_LABEL.p().cast());
            message.m_arguments.push_back_copy_7(argument.p());
            let v = estimated_value_size(isolate, arg);
            let p = message.m_v8_size.p();
            *p.m() = (*p).wrapping_add(v);
        }
        let mut sep = false;
        for arg in rt::values(arguments.begin().__i, arguments.end().__i) {
            if isolate.is_execution_terminating() {
                break;
            }
            if sep {
                rt::object!(t = String16::construct_from_str(c" ".p()));
                message.m_message.add_assign(t);
            } else {
                sep = true;
            }
            rt::object!(String16, t = V8ValueStringBuilder::to_string_with_value(arg, v8_context));
            message.m_message.add_assign(t);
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
            inspector.client().dyn_console_api_message(
                group_id,
                context_id,
                client_level,
                Ptr::to(&mut to_string_view(message.m_message.p())),
                Ptr::to(&mut to_string_view(message.m_url.p())),
                message.m_line_number,
                message.m_column_number,
                message.m_stack_trace.get().cast(),
            );
        }
        core::mem::forget(_message);
        message
    }

    pub unsafe fn create_for_exception(
        timestamp: f64,
        detailed_message: Ptr<String16>,
        url: Ptr<String16>,
        line_number: u32,
        column_number: u32,
        mut stack_trace: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
        script_id: i32,
        isolate: Ptr<Isolate>,
        message: Ptr<String16>,
        context_id: i32,
        exception: Local<Value>,
        exception_id: u32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _stack_trace = rt::guard(stack_trace.p());
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(V8MessageOrigin::Exception, timestamp, message);
        let mut console_message = unique_ptr::<Self, default_delete<Self>>::with_ptr(p);
        let _console_message = rt::guard(console_message.p());
        console_message.set_location(url, line_number, column_number, unique_ptr::new_move(stack_trace.p()), script_id);
        console_message.m().m_exception_id = exception_id;
        console_message.m_detailed_message.assign(detailed_message);
        if context_id != 0 && !exception.base.is_empty() {
            console_message.m().m_context_id = context_id;
            console_message.m_arguments.push_back(Ptr::to(
                &mut rt::scoped(make_shared_with_2_args::<Global<Value>, _, _, _, _>(isolate, exception)).0,
            ));
            let v = estimated_value_size(isolate, exception);
            let p_2 = console_message.m_v8_size.p();
            *p_2.m() = (*p_2).wrapping_add(v);
        }
        core::mem::forget(_console_message);
        console_message
    }

    pub unsafe fn create_for_revoked_exception(
        timestamp: f64,
        message_text: Ptr<String16>,
        revoked_exception_id: u32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct(V8MessageOrigin::RevokedException, timestamp, message_text);
        let mut message = unique_ptr::<Self, default_delete<Self>>::with_ptr(p);
        let _message = rt::guard(message.p());
        message.m().m_revoked_exception_id = revoked_exception_id;
        core::mem::forget(_message);
        message
    }

    pub unsafe fn context_destroyed(&self, context_id: i32) {
        if context_id != self.m_context_id {
            return;
        }
        self.m().m_context_id = 0;
        if self.m_message.is_empty() {
            rt::object!(t = String16::construct_from_str(c"<message collected>".p()));
            self.m_message.assign_move(t);
        }
        self.m_arguments.clear_2();
        self.m().m_v8_size = 0;
    }
}

impl V8ConsoleMessageStorage {
    // ------------------------ V8ConsoleMessageStorage
    // ----------------------------

    pub unsafe fn construct(&self, inspector: Ptr<V8InspectorImpl>, context_group_id: i32, id: usize) {
        self.m().m_inspector = inspector;
        self.m().m_context_group_id = context_group_id;
        self.m().m_id = id;
        self.m().m_estimated_size = 0;
        self.m().m_messages = deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::new();
        self.m_data.construct();
    }

    pub unsafe fn destroy(&self) {
        self.clear();
        self.m_data.destroy();
        self.m_messages.destroy_2::<64, 64>();
    }
}

pub unsafe fn trace_v8_console_message_event(origin: V8MessageOrigin, type_: ConsoleAPIType) {
    // Change in this function requires adjustment of Catapult/Telemetry metric
    // tracing/tracing/metrics/console_error_metric.html.
    // See https://crbug.com/880432
}

impl V8ConsoleMessageStorage {
    pub unsafe fn add_message(&self, mut message: unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>) {
        let _message = rt::guard(message.p());
        let context_group_id = self.m_context_group_id;
        let inspector = self.m_inspector;
        // Capture our own id before any reentrant code can run (see
        // forEachSession() below).
        let current_id = self.id();
        if matches!(message.type_(), ConsoleAPIType::Clear) {
            self.clear();
        }
        trace_v8_console_message_event(message.origin(), message.type_());
        inspector.for_each_session(
            context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!({
                    let message = message.p();
                    move |session: Ptr<V8InspectorSessionImpl>| {
                        if matches!(message.origin(), V8MessageOrigin::Console) {
                            session.console_agent().message_added(message.get());
                        }
                        session.runtime_agent().message_added(message.get());
                    }
                }))
                .0,
            ),
        );
        let inspector_storage = inspector.console_message_storage(context_group_id);
        if inspector_storage.is_null() || inspector_storage.id() != current_id {
            return;
        }
        // Notifying the sessions above can run arbitrary JavaScript (i.e. custom
        // formatters when generating previews for the message arguments), which
        // might destroy the context that the message belongs to. In that case
        // contextDestroyed() was already called on this storage, but since the
        // message is not yet in m_messages, its arguments were not released, and
        // would keep objects from the destroyed context alive. So we release them
        // here, just like contextDestroyed() would have done.
        let context_id = message.context_id();
        if context_id != 0 && inspector.context_group_id_i32(context_id) != context_group_id {
            message.context_destroyed(context_id);
        }
        // DCHECK(m_messages.size() <= maxConsoleMessageCount);
        if self.m_messages.size() == MAX_CONSOLE_MESSAGE_COUNT as usize {
            self.m().m_estimated_size =
                self.m_estimated_size.wrapping_sub(self.m_messages.front::<64>().estimated_size());
            self.m_messages.pop_front::<64>();
        }
        while self.m_estimated_size.wrapping_add(message.estimated_size()) > MAX_CONSOLE_MESSAGE_V8_SIZE
            && !self.m_messages.empty()
        {
            self.m().m_estimated_size =
                self.m_estimated_size.wrapping_sub(self.m_messages.front::<64>().estimated_size());
            self.m_messages.pop_front::<64>();
        }
        self.m_messages.push_back::<64>(message.p());
        self.m().m_estimated_size =
            self.m_estimated_size.wrapping_add(self.m_messages.back_mut::<64>().estimated_size());
    }

    pub unsafe fn clear(&self) {
        self.m_messages.clear::<64, 64>();
        self.m().m_estimated_size = 0;
        self.m_inspector.for_each_session(
            self.m_context_group_id,
            Ptr::to(
                &mut rt::scoped::<function<*const __policy_storage, *mut V8InspectorSessionImpl>>(rt::function!(
                    |session: Ptr<V8InspectorSessionImpl>| {
                        rt::object!(t = String16::construct_from_str(c"console".p()));
                        session.release_object_group_string16(t);
                    }
                ))
                .0,
            ),
        );
        let begin = self.m_data.begin_mut();
        let end = self.m_data.end_mut();
        while ne(begin, end) {
            let data = begin.deref();
            data.second.m_counters.clear();
            data.second.m_reported_deprecation_messages.clear::<__tree_node<String16, String16>>();
            begin.inc();
        }
    }

    pub unsafe fn should_report_deprecation_message(&self, context_id: i32, method: Ptr<String16>) -> bool {
        let reported_deprecation_messages = self.m_data.index_copy(context_id.p()).m_reported_deprecation_messages.p();
        let it = reported_deprecation_messages.find_mut(method);
        if ne_tree_const_iterator(it, reported_deprecation_messages.end_mut()) {
            return false;
        }
        reported_deprecation_messages.insert_tree_const_iterator_copy_string16(it, method);
        true
    }

    pub unsafe fn count(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> i32 {
        rt::temp!(t, pair<i32, String16>);
        let p = self.m_data.index_copy(context_id.p()).m_counters.index_2({
            *t.p().m() = pair::with_u1_4::<_, false, (), (), ()>(console_context_id, label);
            t.live()
        });
        *p.m() = (*p).wrapping_add(1);
        *p
    }

    pub unsafe fn count_reset(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> bool {
        let counters = self.m_data.index_copy(context_id.p()).m_counters.p();
        let it = counters.find_mut(Ptr::to(
            &mut rt::scoped(pair::<i32, String16>::with_u1_4::<_, false, (), (), ()>(console_context_id, label)).0,
        ));
        if eq(it, counters.end_mut()) {
            return false;
        }
        counters.erase_tree_iterator(it);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> bool {
        self.m_data
            .index_copy(context_id.p())
            .m_timers
            .try_emplace(
                Ptr::to(
                    &mut rt::scoped(pair::<i32, String16>::with_u1_4::<_, false, (), (), ()>(
                        console_context_id,
                        label,
                    ))
                    .0,
                ),
                Ptr::to(&mut self.m_inspector.client().dyn_current_time_ms()),
            )
            .second
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_log(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> optional_2<f64> {
        let timers = self.m_data.index_copy(context_id.p()).m_timers.p();
        let it: __map_iterator<TreeIteratorF64> = {
            rt::object!(pair<i32, String16>, t = make_pair_2::<Ptr<i32>, Ptr<String16>, i32, String16, i32>(console_context_id, label));
            timers.find_mut(t)
        };
        if eq(it, timers.end_mut()) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(self.m_inspector.client().dyn_current_time_ms() - it.second)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn time_end(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> optional_2<f64> {
        let timers = self.m_data.index_copy(context_id.p()).m_timers.p();
        let it: __map_iterator<TreeIteratorF64> = {
            rt::object!(pair<i32, String16>, t = make_pair_2::<Ptr<i32>, Ptr<String16>, i32, String16, i32>(console_context_id, label));
            timers.find_mut(t)
        };
        if eq(it, timers.end_mut()) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let result = self.m_inspector.client().dyn_current_time_ms() - it.second;
        timers.erase_tree_iterator(it);
        optional_2::from_value(result)
    }

    pub unsafe fn context_destroyed(&self, context_id: i32) {
        self.m().m_estimated_size = 0;
        let mut i: usize = 0;
        while i < self.m_messages.size() {
            self.m_messages.index_mut::<64>(i).context_destroyed(context_id);
            self.m().m_estimated_size =
                self.m_estimated_size.wrapping_add(self.m_messages.index_mut::<64>(i).estimated_size());
            i += 1;
        }
        let it = self.m_data.find_mut(context_id.p());
        if ne(it, self.m_data.end_mut()) {
            self.m_data.erase_value_2(context_id.p());
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_console_message.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
