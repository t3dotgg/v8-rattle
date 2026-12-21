// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console-message.cc, src/inspector/v8-console-message.h
// What libv8.so has in another form than src/inspector/v8_console_message.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringView, V8InspectorClientVtable, V8StackTrace};
use crate::src::inspector::v8_stack_trace_impl::V8StackTraceImplVtable;

impl V8ConsoleMessage {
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
            let object = self.m_stack_trace.arrow();
            rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).frames)(t.p().raw(), object.raw());
            !t.live().empty()
        } {
            let object = self.m_stack_trace.arrow();
            rt::temp!(t, vector<V8StackFrame, allocator<V8StackFrame>>);
            ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).frames)(t.p().raw(), object.raw());
            self.m().m_script_id = t.live().index_mut(0).script_id;
        }
    }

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
        if stack_trace.to_bool()
            && !{
                let object = stack_trace.arrow();
                ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).is_empty)(object.raw())
            }
        {
            {
                let object = stack_trace.arrow();
                let mut t: StringView =
                    rt::same_bytes(((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_source_url)(object.raw()));
                rt::object!(String16, t_2 = to_string16(t.p()));
                message.m_url.assign_move(t_2);
            }
            let object = stack_trace.arrow();
            message.m().m_line_number =
                ((*object.cast::<Ptr<V8StackTraceImplVtable>>()).top_line_number)(object.raw()) as u32;
            let object_2 = stack_trace.arrow();
            message.m().m_column_number =
                ((*object_2.cast::<Ptr<V8StackTraceImplVtable>>()).top_column_number)(object_2.raw()) as u32;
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
            let object = inspector.client();
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).console_api_message_2)(
                object.raw(),
                group_id,
                context_id,
                client_level,
                Ptr::to(&mut to_string_view(message.m_message.p())).raw(),
                Ptr::to(&mut to_string_view(message.m_url.p())).raw(),
                message.m_line_number,
                message.m_column_number,
                message.m_stack_trace.get().raw() as *mut V8StackTrace,
            );
        }
        core::mem::forget(_message);
        message
    }
}

impl V8ConsoleMessageStorage {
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
                Ptr::to(&mut {
                    let object = self.m_inspector.client();
                    ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw())
                }),
            )
            .second
    }

    pub unsafe fn time_log(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> optional_2<f64> {
        let timers = self.m_data.index_copy(context_id.p()).m_timers.p();
        let it: __map_iterator<TreeIteratorF64> = {
            rt::object!(pair<i32, String16>, t = make_pair_2::<Ptr<i32>, Ptr<String16>, i32, String16, i32>(console_context_id, label));
            timers.find_mut(t)
        };
        if eq(it, timers.end_mut()) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let object = self.m_inspector.client();
        optional_2::from_value(
            ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw()) - it.second,
        )
    }

    pub unsafe fn time_end(&self, context_id: i32, console_context_id: i32, label: Ptr<String16>) -> optional_2<f64> {
        let timers = self.m_data.index_copy(context_id.p()).m_timers.p();
        let it: __map_iterator<TreeIteratorF64> = {
            rt::object!(pair<i32, String16>, t = make_pair_2::<Ptr<i32>, Ptr<String16>, i32, String16, i32>(console_context_id, label));
            timers.find_mut(t)
        };
        if eq(it, timers.end_mut()) {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        let object = self.m_inspector.client();
        let result: f64 = ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw()) - it.second;
        timers.erase_tree_iterator(it);
        optional_2::from_value(result)
    }
}
