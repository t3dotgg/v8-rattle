// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console.cc, src/inspector/v8-console.h
// What libv8.so has in another form than src/inspector/v8_console.rs, or alone.

use super::*;
use crate::include::cppgc::allocation::{
    ConstructWithInspector, ConstructWithIsolate_2, make_garbage_collected_allocation_handle_3_2,
};
use crate::include::cppgc::trace_trait::DynTrace;
use crate::include::v8_inspector::{V8InspectorClientVtable, V8InspectorSessionInspectableVtable};
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

impl V8Console {
    pub unsafe extern "C" fn call_c_create_task(p0: *const FunctionCallbackInfo<Value>) { Self::call_create_task(p0) }

    pub unsafe extern "C" fn call_c_memory_getter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_getter_callback(p0)
    }

    pub unsafe extern "C" fn call_c_memory_setter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_setter_callback(p0)
    }

    pub unsafe extern "C" fn call_c_copy_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_copy_callback(p0)
    }

    pub unsafe extern "C" fn call_c_debug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_debug_function_callback(p0)
    }

    pub unsafe extern "C" fn call_c_inspect_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspect_callback(p0)
    }

    pub unsafe extern "C" fn call_c_inspected_object0(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object0(p0)
    }

    pub unsafe extern "C" fn call_c_inspected_object1(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object1(p0)
    }

    pub unsafe extern "C" fn call_c_inspected_object2(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object2(p0)
    }

    pub unsafe extern "C" fn call_c_inspected_object3(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object3(p0)
    }

    pub unsafe extern "C" fn call_c_inspected_object4(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object4(p0)
    }

    pub unsafe extern "C" fn call_c_keys_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_keys_callback(p0)
    }

    pub unsafe extern "C" fn call_c_last_evaluation_result_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_last_evaluation_result_callback(p0)
    }

    pub unsafe extern "C" fn call_c_monitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_monitor_function_callback(p0)
    }

    pub unsafe extern "C" fn call_c_query_objects_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_query_objects_callback(p0)
    }

    pub unsafe extern "C" fn call_c_undebug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_undebug_function_callback(p0)
    }

    pub unsafe extern "C" fn call_c_unmonitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_unmonitor_function_callback(p0)
    }

    pub unsafe extern "C" fn call_c_values_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_values_callback(p0)
    }

    pub unsafe extern "C" fn call_c_clear(p0: *const FunctionCallbackInfo<Value>) { Self::call_clear(p0) }

    pub unsafe extern "C" fn call_c_dir(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir(p0) }

    pub unsafe extern "C" fn call_c_dir_xml(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir_xml(p0) }

    pub unsafe extern "C" fn call_c_profile(p0: *const FunctionCallbackInfo<Value>) { Self::call_profile(p0) }

    pub unsafe extern "C" fn call_c_profile_end(p0: *const FunctionCallbackInfo<Value>) { Self::call_profile_end(p0) }

    pub unsafe extern "C" fn call_c_table(p0: *const FunctionCallbackInfo<Value>) { Self::call_table(p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8ConsoleVtable {
    pub trace: unsafe extern "C" fn(*const V8Console, *mut Visitor),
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

unsafe extern "C" fn v8_console_vtable_trace(p0: *const V8Console, p1: *mut Visitor) { V8Console::trace(p0, p1) }

pub static V8_CONSOLE_VTABLE: rt::Const<(rt::VTable<V8ConsoleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: V8ConsoleVtable {
        trace: v8_console_vtable_trace,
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

rt::forward!(CommandLineAPIScopeData as ConstructWithIsolate_2<Isolate, Local<Object>>: construct(this: *mut Self, isolate: *mut Isolate, command_line_api: Local<Object>) = Self::construct);

rt::forward!(CommandLineAPIData as ConstructWithIsolate_2<V8Console, i32>: construct(this: *mut Self, console: *mut V8Console, session_id: i32) = Self::construct);

impl TaskInfo {
    pub unsafe extern "C" fn run_task_c(p0: *const FunctionCallbackInfo<Value>) { Self::run_task(p0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaskInfoVtable {
    pub destroy: unsafe extern "C" fn(*mut TaskInfo),
    pub delete: unsafe extern "C" fn(*mut TaskInfo),
    pub get_human_readable_name: unsafe extern "C" fn(*const TaskInfo) -> *const i8,
    pub get_wrapper_type_info: unsafe extern "C" fn(*const TaskInfo) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe extern "C" fn(*const TaskInfo, *mut Visitor),
}

unsafe extern "C" fn task_info_vtable_destroy(p0: *mut TaskInfo) { TaskInfo::destroy(p0) }

unsafe extern "C" fn task_info_vtable_delete(p0: *mut TaskInfo) {
    TaskInfo::destroy(p0);
    GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn task_info_vtable_get_human_readable_name(p0: *const TaskInfo) -> *const i8 {
    ObjectWrappable::get_human_readable_name(p0 as *const ObjectWrappable)
}

unsafe extern "C" fn task_info_vtable_get_wrapper_type_info(p0: *const TaskInfo) -> *const ObjectWrapperTypeInfo {
    ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable)
}

unsafe extern "C" fn task_info_vtable_trace(p0: *const TaskInfo, p1: *mut Visitor) { TaskInfo::trace(p0, p1) }

pub static TASK_INFO_VTABLE: rt::Const<(rt::VTable<TaskInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TaskInfoVtable {
        destroy: task_info_vtable_destroy,
        delete: task_info_vtable_delete,
        get_human_readable_name: task_info_vtable_get_human_readable_name,
        get_wrapper_type_info: task_info_vtable_get_wrapper_type_info,
        trace: task_info_vtable_trace,
    },
},));

impl ConsoleHelper {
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
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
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
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
                    &raw mut stack_trace,
                    &mut rt::scoped(V8StackTraceImpl::capture(V8InspectorImpl::debugger((*this).m_inspector), 1)).0,
                );
            }
            _ => {
                // All other APIs get a full stack trace only when the debugger is
                // attached, otherwise record only the top frame.
                unique_ptr::<V8StackTraceImpl, default_delete<V8StackTraceImpl>>::assign_move_v8_stack_trace_impl(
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
            V8ConsoleMessage::create_for_console_api(Self::context(this), Self::context_id(this), Self::group_id(this), (*this).m_inspector, {
                let object = V8InspectorImpl::client((*this).m_inspector);
                ((**(object as *const *const V8InspectorClientVtable)).current_time_ms)(object)
            }, type_, arguments, {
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
}

pub unsafe fn create_bound_function_property(
    context: Local<Context>,
    console: Local<Object>,
    data: Local<Data>,
    name: *const i8,
    callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

rt::forward!(V8Console as ConstructWithInspector<V8InspectorImpl>: construct(this: *mut Self, inspector: *mut V8InspectorImpl) = Self::construct);

impl V8Console {
    pub unsafe fn clear(this: *mut Self, info: *const ConsoleCallArguments, console_context: *const ConsoleContext) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, (*this).m_inspector));
        if ConsoleHelper::group_id(&raw const helper) == 0 {
            return;
        }
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).console_clear)(
            object,
            ConsoleHelper::group_id(&raw const helper),
        );
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"console.clear".as_ptr());
            ConsoleHelper::report_call_with_default_argument(&raw mut helper, ConsoleAPIType::Clear, t.live());
        }
    }
}

impl V8Console {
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
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).console_time)(
            object,
            V8InspectorImpl::isolate((*this).m_inspector),
            rt::same_bytes(label),
        );
    }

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
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).console_time_end)(
            object,
            V8InspectorImpl::isolate((*this).m_inspector),
            rt::same_bytes(label),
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
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).console_time_stamp_with_args)(
            object,
            isolate,
            rt::same_bytes(label),
            &raw const args,
        );
    }

    /// TODO(foolip): There is no spec for the Memory Info API, see blink-dev:
    /// https://groups.google.com/a/chromium.org/d/msg/blink-dev/g5YRCGpC9vs/b4OJz71NmPwJ
    pub unsafe fn memory_getter_callback(this: *mut Self, info: *const FunctionCallbackInfo<Value>) {
        let mut memory_value = Local::<Value>::new();
        let object = V8InspectorImpl::client((*this).m_inspector);
        if !MaybeLocal::<Value>::to_local(
            &rt::same_bytes::<_, MaybeLocal<Value>>(((**(object as *const *const V8InspectorClientVtable))
                .memory_info)(
                object,
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::same_bytes(Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info))),
            )),
            &raw mut memory_value,
        ) {
            return;
        }
        ReturnValue::<Value>::set_local::<Value>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            memory_value,
        );
    }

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
        let task_info = make_garbage_collected_allocation_handle_3_2::<Isolate, *mut Self, TaskInfo>(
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
        ((**((*this).m_inspector as *const *const V8InspectorImplVtable)).async_task_scheduled)(
            (*this).m_inspector,
            task_name,
            task_id,
            /* recurring */ true,
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), task);
    }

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
            Some(TaskInfo::run_task_c),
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
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(TASK_INFO_VTABLE);
        let inspector = get_inspector((*this).m_isolate) as *mut V8InspectorImpl;
        if !inspector.is_null() {
            ((**(inspector as *const *const V8InspectorImplVtable)).async_task_canceled)(inspector, Self::id(this));
        }
        unique_ptr::<i8, default_delete<i8>>::destroy_3(&raw mut (*this).m_id);
        ObjectWrappable::destroy(this as *mut ObjectWrappable);
    }
}

impl TaskInfo {
    #[inline(always)]
    pub unsafe fn dyn_trace(this: *const Self, visitor: *mut Visitor) {
        ((**(this as *const *const TaskInfoVtable)).trace)(this, visitor)
    }
}

rt::forward!(TaskInfo as DynTrace: dyn_trace(this: *const Self, visitor: *mut Visitor) = Self::dyn_trace);

impl TaskInfo {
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
        ((**((*console).m_inspector as *const *const V8InspectorImplVtable)).async_task_started)(
            (*console).m_inspector,
            Self::id(task_info),
        );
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
        ((**((*console).m_inspector as *const *const V8InspectorImplVtable)).async_task_finished)(
            (*console).m_inspector,
            Self::id(task_info),
        );
    }
}

rt::forward!(CommandLineAPIData as Trace: trace(this: *const Self, visitor: *mut Visitor) = Self::trace);

rt::forward!(V8Console as Trace: trace(this: *const Self, visitor: *mut Visitor) = Self::trace);

impl V8Console {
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
                    rt::same_bytes(((**(object as *const *const V8InspectorSessionInspectableVtable)).get)(
                        object,
                        rt::same_bytes(Isolate::get_current_context(isolate)),
                    )),
                );
            } else {
                ReturnValue::<Value>::set_local::<Primitive>(
                    &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                    undefined(isolate),
                );
            }
        }
    }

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
                Some(Self::call_c_memory_getter_callback),
                data,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
            )),
            MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(Self::call_c_memory_setter_callback),
                data,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            )),
            NONE,
        );
    }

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
            Some(Self::call_c_create_task),
            SideEffectType::HasSideEffect,
        );
    }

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
            Some(Self::call_c_dir),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dirxml".as_ptr(),
            Some(Self::call_c_dir_xml),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profile".as_ptr(),
            Some(Self::call_c_profile),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profileEnd".as_ptr(),
            Some(Self::call_c_profile_end),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"clear".as_ptr(),
            Some(Self::call_c_clear),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"table".as_ptr(),
            Some(Self::call_c_table),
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
            Some(Self::call_c_keys_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"values".as_ptr(),
            Some(Self::call_c_values_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"debug".as_ptr(),
            Some(Self::call_c_debug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"undebug".as_ptr(),
            Some(Self::call_c_undebug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"monitor".as_ptr(),
            Some(Self::call_c_monitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"unmonitor".as_ptr(),
            Some(Self::call_c_unmonitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"inspect".as_ptr(),
            Some(Self::call_c_inspect_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"copy".as_ptr(),
            Some(Self::call_c_copy_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"queryObjects".as_ptr(),
            Some(Self::call_c_query_objects_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$_".as_ptr(),
            Some(Self::call_c_last_evaluation_result_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$0".as_ptr(),
            Some(Self::call_c_inspected_object0),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$1".as_ptr(),
            Some(Self::call_c_inspected_object1),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$2".as_ptr(),
            Some(Self::call_c_inspected_object2),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$3".as_ptr(),
            Some(Self::call_c_inspected_object3),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$4".as_ptr(),
            Some(Self::call_c_inspected_object4),
            SideEffectType::HasNoSideEffect,
        );
        let object = V8InspectorImpl::client((*this).m_inspector);
        ((**(object as *const *const V8InspectorClientVtable)).install_additional_command_line_api)(
            object,
            rt::same_bytes(context),
            rt::same_bytes(command_line_api),
        );
        command_line_api
    }
}

rt::forward!(CommandLineAPIScopeData as Trace: trace(this: *const Self, visitor: *mut Visitor) = Self::trace);

impl CommandLineAPIScope {
    pub unsafe extern "C" fn accessor_getter_callback_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter_callback(rt::same_bytes(p0), p1)
    }

    pub unsafe extern "C" fn accessor_setter_callback_c(
        p0: usize,
        p1: usize,
        p2: *const PropertyCallbackInfo<Boolean>,
    ) {
        Self::accessor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }
}

impl CommandLineAPIScope {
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
                    Some(Self::accessor_getter_callback_c),
                    Some(Self::accessor_setter_callback_c),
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
}
