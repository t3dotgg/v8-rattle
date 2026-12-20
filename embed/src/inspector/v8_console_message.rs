// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h
// What libv8.so has in another form than src/inspector/v8_console_message.rs, or alone.

use super::*;
use crate::include::v8_inspector::V8InspectorClientVtable;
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
        <shared_ptr<V8StackTraceImpl>>::assign_unique_ptr::<
            unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
            default_delete<V8StackTraceImpl>,
        >(&raw mut (*this).m_stack_trace, &raw mut stack_trace);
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
            unique_ptr::<Self, default_delete<Self>>::with_p(p)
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
        <shared_ptr<V8StackTraceImpl>>::assign_unique_ptr::<
            unique_ptr<V8StackTraceImpl, default_delete<V8StackTraceImpl>>,
            default_delete<V8StackTraceImpl>,
        >(&raw mut (*message.arrow()).m_stack_trace, &raw mut stack_trace);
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
            VectorValueGlobal::push_back_copy_8(&raw mut (*message.arrow()).m_arguments, &raw const argument);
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
    pub unsafe fn time(this: *mut Self, context_id: i32, console_context_id: i32, label: *const String16) -> bool {
        MapF64::try_emplace(
            &raw mut (*MapPerContextData::index_copy_per_context_data(&raw mut (*this).m_data, &raw const context_id))
                .m_timers,
            &mut rt::scoped(pair::<i32, String16>::with_u1_4::<*const String16, (), false, (), ()>(
                console_context_id,
                label,
            ))
            .0,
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
        let timers =
            &raw mut (*MapPerContextData::index_copy_per_context_data(&raw mut (*this).m_data, &raw const context_id))
                .m_timers;
        let it: __map_iterator<TreeIteratorF64> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref::<i32, String16>(t.p(), console_context_id, label);
            MapF64::find_mut_i32(timers, t.live())
        };
        if eq::<pair<i32, String16>, f64, TreeNodeF64>(it, MapF64::end_mut(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        optional::from_v(
            ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
                - (*__map_iterator::<TreeIteratorF64>::arrow(&raw const it)).second,
        )
    }

    pub unsafe fn time_end(
        this: *mut Self,
        context_id: i32,
        console_context_id: i32,
        label: *const String16,
    ) -> optional<f64> {
        let timers =
            &raw mut (*MapPerContextData::index_copy_per_context_data(&raw mut (*this).m_data, &raw const context_id))
                .m_timers;
        let it: __map_iterator<TreeIteratorF64> = {
            rt::temp!(t, pair<i32, String16>);
            make_pair_ref::<i32, String16>(t.p(), console_context_id, label);
            MapF64::find_mut_i32(timers, t.live())
        };
        if eq::<pair<i32, String16>, f64, TreeNodeF64>(it, MapF64::end_mut(timers)) {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        let result: f64 = ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
            - (*__map_iterator::<TreeIteratorF64>::arrow(&raw const it)).second;
        MapF64::erase_tree_iterator_value_type___tree_iterator___map_iterator_2(timers, it);
        optional::from_v(result)
    }
}
