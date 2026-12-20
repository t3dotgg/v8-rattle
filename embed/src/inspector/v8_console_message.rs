// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h
// What libv8.so has in another form than src/inspector/v8_console_message.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
use crate::lib::functional::__policy_func;
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

impl V8ConsoleMessage {
    pub unsafe fn set_location(
        this: *mut Self,
        url: *const String16,
        line_number: u32,
        column_number: u32,
        mut stack_trace: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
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
            String16::assign_move(&raw mut (*this).m_url, &mut rt::scoped(String16::new()).0);
        } else {
            String16::assign(&raw mut (*this).m_url, url);
        }
        (*this).m_line_number = line_number;
        (*this).m_column_number = column_number;
        shared_ptr::assign_unique_ptr::<default_delete<V8StackTraceImpl>, _>(
            &raw mut (*this).m_stack_trace,
            &raw mut stack_trace,
        );
        (*this).m_script_id = script_id;
        if {
            rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
            (*this).m_script_id == 0
                && (*this).m_stack_trace.to_bool()
                && !vector::<V8StackFrame, allocator<V8StackFrame>>::empty({
                    let object = (*this).m_stack_trace.arrow() as *const V8StackTraceImpl;
                    ((**(object as *const *const V8StackTraceImplVtable)).frames)(t.p(), object);
                    t.live()
                })
        } {
            {
                rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
                let object = (*this).m_stack_trace.arrow() as *const V8StackTraceImpl;
                ((**(object as *const *const V8StackTraceImplVtable)).frames)(t.p(), object);
                (*this).m_script_id =
                    (*vector::<V8StackFrame, allocator<V8StackFrame>>::index_mut(t.live(), 0)).script_id;
            }
        }
    }

    pub unsafe fn create_for_console_api(
        v8_context: Local<Context>,
        context_id: i32,
        group_id: i32,
        inspector: *mut V8InspectorImpl,
        timestamp: f64,
        type_: ConsoleAPIType,
        arguments: span<Local<Value>, *const Local<Value>>,
        console_context: *const String16,
        mut stack_trace: unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _stack_trace = rt::guard(&raw mut stack_trace);
        let isolate = Isolate::get_current();
        let mut message: unique_ptr<Self, default_delete<Self>> = {
            rt::temp!(t, String16);
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            *t.p() = String16::new();
            Self::construct(p, V8MessageOrigin::Console, timestamp, t.live());
            unique_ptr::<Self, default_delete<Self>>::with_ptr(p)
        };
        let _message = rt::guard(&raw mut message);
        if stack_trace.to_bool()
            && !{
                let object = stack_trace.arrow() as *const V8StackTraceImpl;
                ((**(object as *const *const V8StackTraceImplVtable)).is_empty)(object)
            }
        {
            {
                let mut t = rt::room!(StringView);
                rt::temp!(t_2, String16);
                to_string16(t_2.p(), {
                    let object = stack_trace.arrow() as *const V8StackTraceImpl;
                    t = ((**(object as *const *const V8StackTraceImplVtable)).top_source_url)(object);
                    &raw const t
                });
                let a = t_2.live();
                String16::assign_move(&raw mut (*message.arrow()).m_url, a);
            }
            let object = stack_trace.arrow() as *const V8StackTraceImpl;
            (*message.arrow()).m_line_number =
                ((**(object as *const *const V8StackTraceImplVtable)).top_line_number)(object) as u32;
            let object_2 = stack_trace.arrow() as *const V8StackTraceImpl;
            (*message.arrow()).m_column_number =
                ((**(object_2 as *const *const V8StackTraceImplVtable)).top_column_number)(object_2) as u32;
        }
        shared_ptr::assign_unique_ptr::<default_delete<V8StackTraceImpl>, _>(
            &raw mut (*message.arrow()).m_stack_trace,
            &raw mut stack_trace,
        );
        String16::assign(&raw mut (*message.arrow()).m_console_context, console_context);
        (*message.arrow()).m_type = type_;
        (*message.arrow()).m_context_id = context_id;
        for arg in rt::values(arguments.begin().__i, arguments.end().__i) {
            rt::scoped!(
                shared_ptr<Global<Value>>,
                argument = make_shared_with_2_args::<Global<Value>, _, _, _, _>(isolate, arg)
            );
            PersistentBase::annotate_strong_retainer(
                argument.arrow() as *mut PersistentBase<Value>,
                GLOBAL_CONSOLE_MESSAGE_HANDLE_LABEL.p() as *const i8,
            );
            VectorValueGlobal::push_back_copy_7(&raw mut (*message.arrow()).m_arguments, &raw const argument);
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
}

impl V8ConsoleMessageStorage {
    pub unsafe fn add_message(
        this: *mut Self,
        mut message: unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>,
    ) {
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
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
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
        if deque::size(&raw const (*this).m_messages) == MAX_CONSOLE_MESSAGE_COUNT as usize {
            (*this).m_estimated_size = (*this).m_estimated_size.wrapping_sub(V8ConsoleMessage::estimated_size(
                (*deque::front::<64>(&raw mut (*this).m_messages)).arrow(),
            ));
            deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::pop_front_v8_console_message(
                &raw mut (*this).m_messages,
            );
        }
        while (*this).m_estimated_size.wrapping_add(V8ConsoleMessage::estimated_size(message.arrow()))
            > MAX_CONSOLE_MESSAGE_V8_SIZE
            && !deque::empty(&raw const (*this).m_messages)
        {
            (*this).m_estimated_size = (*this).m_estimated_size.wrapping_sub(V8ConsoleMessage::estimated_size(
                (*deque::front::<64>(&raw mut (*this).m_messages)).arrow(),
            ));
            deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::pop_front_v8_console_message(
                &raw mut (*this).m_messages,
            );
        }
        deque::push_back::<64>(&raw mut (*this).m_messages, &raw mut message);
        (*this).m_estimated_size = (*this).m_estimated_size.wrapping_add(V8ConsoleMessage::estimated_size(
            (*deque::back_mut::<64>(&raw mut (*this).m_messages)).arrow(),
        ));
    }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn clear(this: *mut Self) {
        deque::<unique_ptr<V8ConsoleMessage, default_delete<V8ConsoleMessage>>>::clear_v8_console_message(
            &raw mut (*this).m_messages,
        );
        (*this).m_estimated_size = 0;
        {
            rt::temp!(t, function<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>);
            V8InspectorImpl::for_each_session((*this).m_inspector, (*this).m_context_group_id, {
                function::<__policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>>::construct(
                    t.p(),
                    ClearClosure { _empty: 0 },
                );
                t.live()
            });
        }
        let mut begin = MapPerContextData::begin_mut(&raw mut (*this).m_data);
        let end = MapPerContextData::end_mut(&raw mut (*this).m_data);
        while ne(begin, end) {
            let data = MapIteratorPerContextData::deref(&raw const begin);
            MapI32I32Pair::clear_3(&raw mut (*data).second.m_counters);
            SetString16::clear::<__tree_node<String16, String16>>(
                &raw mut (*data).second.m_reported_deprecation_messages,
            );
            MapIteratorPerContextData::inc(&raw mut begin);
        }
    }
}

impl V8ConsoleMessageStorage {
    pub unsafe fn time(this: *mut Self, context_id: i32, console_context_id: i32, label: *const String16) -> bool {
        MapF64::try_emplace(
            &raw mut (*MapPerContextData::index_copy(&raw mut (*this).m_data, &raw const context_id)).m_timers,
            &mut rt::scoped(pair::<i32, String16>::with_u1_4::<_, (), false, (), ()>(console_context_id, label)).0,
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
        let timers = &raw mut (*MapPerContextData::index_copy(&raw mut (*this).m_data, &raw const context_id)).m_timers;
        let it: __map_iterator<TreeIteratorF64> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref(t.p(), console_context_id, label);
            MapF64::find_mut(timers, t.live())
        };
        if eq(it, MapF64::end_mut(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        optional::from_value(
            ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
                - (*__map_iterator::arrow(&raw const it)).second,
        )
    }

    pub unsafe fn time_end(
        this: *mut Self,
        context_id: i32,
        console_context_id: i32,
        label: *const String16,
    ) -> optional<f64> {
        let timers = &raw mut (*MapPerContextData::index_copy(&raw mut (*this).m_data, &raw const context_id)).m_timers;
        let it: __map_iterator<TreeIteratorF64> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref(t.p(), console_context_id, label);
            MapF64::find_mut(timers, t.live())
        };
        if eq(it, MapF64::end_mut(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        let result: f64 = ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
            - (*__map_iterator::arrow(&raw const it)).second;
        MapF64::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(timers, it);
        optional::from_value(result)
    }
}
