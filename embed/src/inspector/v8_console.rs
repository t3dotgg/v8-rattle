// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-console.cc, src/inspector/v8-console.h
// What libv8.so has in another form than src/inspector/v8_console.rs, or alone.

use super::*;
use crate::include::v8_inspector::{V8InspectorClientVtable, V8InspectorSessionInspectableVtable};
use crate::src::inspector::v8_inspector_impl::V8InspectorImplVtable;

impl V8Console {
    pub unsafe extern "C" fn call_c_create_task(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_create_task(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_memory_getter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_getter_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_memory_setter_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_memory_setter_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_copy_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_copy_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_debug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_debug_function_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspect_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspect_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspected_object0(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object0(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspected_object1(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object1(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspected_object2(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object2(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspected_object3(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object3(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_inspected_object4(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_inspected_object4(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_keys_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_keys_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_last_evaluation_result_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_last_evaluation_result_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_monitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_monitor_function_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_query_objects_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_query_objects_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_undebug_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_undebug_function_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_unmonitor_function_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_unmonitor_function_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_values_callback(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_values_callback(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_clear(p0: *const FunctionCallbackInfo<Value>) { Self::call_clear(Ptr::new(p0)) }

    pub unsafe extern "C" fn call_c_dir(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir(Ptr::new(p0)) }

    pub unsafe extern "C" fn call_c_dir_xml(p0: *const FunctionCallbackInfo<Value>) { Self::call_dir_xml(Ptr::new(p0)) }

    pub unsafe extern "C" fn call_c_profile(p0: *const FunctionCallbackInfo<Value>) { Self::call_profile(Ptr::new(p0)) }

    pub unsafe extern "C" fn call_c_profile_end(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_profile_end(Ptr::new(p0))
    }

    pub unsafe extern "C" fn call_c_table(p0: *const FunctionCallbackInfo<Value>) { Self::call_table(Ptr::new(p0)) }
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

unsafe extern "C" fn v8_console_vtable_trace(p0: *const V8Console, p1: *mut Visitor) { (*p0).trace(Ptr::new(p1)) }

pub static V8_CONSOLE_VTABLE: rt::Const<(rt::VTable<V8ConsoleVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: V8ConsoleVtable {
        trace: v8_console_vtable_trace,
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

impl TaskInfo {
    pub unsafe extern "C" fn run_task_c(p0: *const FunctionCallbackInfo<Value>) { Self::run_task(Ptr::new(p0)) }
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

unsafe extern "C" fn task_info_vtable_destroy(p0: *mut TaskInfo) { (*p0).destroy() }

unsafe extern "C" fn task_info_vtable_delete(p0: *mut TaskInfo) {
    (*p0).destroy();
    GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn task_info_vtable_get_human_readable_name(p0: *const TaskInfo) -> *const i8 {
    Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw()
}

unsafe extern "C" fn task_info_vtable_get_wrapper_type_info(p0: *const TaskInfo) -> *const ObjectWrapperTypeInfo {
    let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
    p_.raw()
}

unsafe extern "C" fn task_info_vtable_trace(p0: *const TaskInfo, p1: *mut Visitor) { (*p0).trace(Ptr::new(p1)) }

pub static TASK_INFO_VTABLE: rt::Const<(rt::VTable<TaskInfoVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
            V8ConsoleMessage::create_for_console_api(self.context(), self.context_id(), self.group_id(), self.m_inspector, {
                let object = self.m_inspector.client();
                ((*object.cast::<Ptr<V8InspectorClientVtable>>()).current_time_ms)(object.raw())
            }, type_, arguments, {
                console_context_to_string(t.p(), self.isolate(), self.m_console_context);
                t.live()
            }, unique_ptr::new_move(stack_trace.p()))
        });
        if self.group_id() == 0 {
            return;
        }
        self.console_message_storage().add_message(unique_ptr::new_move(message.p()));
    }
}

pub unsafe fn create_bound_function_property(
    context: Local<Context>,
    console: Local<Object>,
    data: Local<Data>,
    name: Ptr<i8>,
    callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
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

impl V8Console {
    pub unsafe fn clear(&self, info: Ptr<ConsoleCallArguments>, console_context: Ptr<ConsoleContext>) {
        rt::scoped!(ConsoleHelper, helper = ConsoleHelper::new(info, console_context, self.m_inspector));
        if helper.group_id() == 0 {
            return;
        }
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).console_clear)(object.raw(), helper.group_id());
        rt::object!(t = String16::construct_from_str(c"console.clear".p()));
        helper.report_call_with_default_argument(ConsoleAPIType::Clear, t);
    }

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
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).console_time)(
            object.raw(),
            self.m_inspector.isolate().raw(),
            rt::same_bytes(label),
        );
    }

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
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).console_time_end)(
            object.raw(),
            self.m_inspector.isolate().raw(),
            rt::same_bytes(label),
        );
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
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).console_time_stamp_with_args)(
            object.raw(),
            isolate.raw(),
            rt::same_bytes(label),
            args.p().raw(),
        );
    }

    /// TODO(foolip): There is no spec for the Memory Info API, see blink-dev:
    /// https://groups.google.com/a/chromium.org/d/msg/blink-dev/g5YRCGpC9vs/b4OJz71NmPwJ
    pub unsafe fn memory_getter_callback(&self, info: Ptr<FunctionCallbackInfo<Value>>) {
        let mut memory_value = Local::<Value>::new();
        let object = self.m_inspector.client();
        if !rt::same_bytes::<_, MaybeLocal<Value>>(((*object.cast::<Ptr<V8InspectorClientVtable>>()).memory_info)(
            object.raw(),
            info.get_isolate().raw(),
            rt::same_bytes(info.get_isolate().get_current_context()),
        ))
        .to_local(memory_value.p())
        {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(memory_value);
    }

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
        ((*self.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).async_task_scheduled)(
            self.m_inspector.raw(),
            rt::same_bytes(task_name),
            task_id.raw(),
            /* recurring */ true,
        );
        Ptr::to(&mut info.get_return_value()).set_local(task);
    }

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
            Some(TaskInfo::run_task_c),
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TASK_INFO_VTABLE));
        let inspector = get_inspector(self.m_isolate).cast::<V8InspectorImpl>();
        if !inspector.is_null() {
            ((*inspector.cast::<Ptr<V8InspectorImplVtable>>()).async_task_canceled)(inspector.raw(), self.id().raw());
        }
        self.m_id.destroy_2();
        ObjectWrappable::destroy(self);
    }

    #[inline(always)]
    pub unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<TaskInfoVtable>>()).trace)(self.p().raw(), visitor.raw())
    }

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
        ((*console.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).async_task_started)(
            console.m_inspector.raw(),
            task_info.id().raw(),
        );
        let mut result = Local::<Value>::new();
        if function
            .call(isolate.get_current_context(), Local::from_local_primitive(undefined(isolate)), 0, Ptr::null())
            .to_local(result.p())
        {
            Ptr::to(&mut info.get_return_value()).set_local(result);
        }
        ((*console.m_inspector.cast::<Ptr<V8InspectorImplVtable>>()).async_task_finished)(
            console.m_inspector.raw(),
            task_info.id().raw(),
        );
    }
}

impl V8Console {
    pub unsafe fn inspected_object(&self, info: Ptr<FunctionCallbackInfo<Value>>, session_id: i32, num: u32) {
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
                Ptr::to(&mut info.get_return_value()).set_local::<Value>(rt::same_bytes(((*object
                    .cast::<Ptr<V8InspectorSessionInspectableVtable>>())
                .get)(
                    object.raw(),
                    rt::same_bytes(isolate.get_current_context()),
                )));
            } else {
                Ptr::to(&mut info.get_return_value()).set_local(undefined(isolate));
            }
        }
    }

    pub unsafe fn install_memory_getter(&self, context: Local<Context>, console: Local<Object>) {
        let isolate = Isolate::get_current();
        let data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(isolate, self.p(), Self::POINTER_TAG));
        console.set_accessor_property(
            Local::from_local(to_v8_string_internalized_str(isolate, c"memory".p())),
            Ptr::to(&mut Function::make(
                context,
                Some(Self::call_c_memory_getter_callback),
                data,
                0,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
            ))
            .to_local_checked(),
            Ptr::to(&mut Function::make(
                context,
                Some(Self::call_c_memory_setter_callback),
                data,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
            ))
            .to_local_checked(),
            NONE,
        );
    }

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
            Some(Self::call_c_create_task),
            SideEffectType::HasSideEffect,
        );
    }

    pub unsafe fn create_command_line_api(&self, context: Local<Context>, mut session_id: i32) -> Local<Object> {
        let isolate = Isolate::get_current();
        rt::object!(microtasks_scope = MicrotasksScope::construct(context, MicrotasksScopeType::DoNotRunMicrotasks));
        let command_line_api = Object::make(isolate);
        command_line_api
            .set_prototype(context, Local::from_local_primitive(null(isolate)))
            .from_maybe(Ptr::to(&mut false));
        let console_data =
            Local::<Data>::from_local_cpp_heap_external(CppHeapExternal::make(isolate, self.p(), Self::POINTER_TAG));
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dir".p(),
            Some(Self::call_c_dir),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"dirxml".p(),
            Some(Self::call_c_dir_xml),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profile".p(),
            Some(Self::call_c_profile),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"profileEnd".p(),
            Some(Self::call_c_profile_end),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"clear".p(),
            Some(Self::call_c_clear),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            console_data,
            c"table".p(),
            Some(Self::call_c_table),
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
            Some(Self::call_c_keys_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"values".p(),
            Some(Self::call_c_values_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"debug".p(),
            Some(Self::call_c_debug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"undebug".p(),
            Some(Self::call_c_undebug_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"monitor".p(),
            Some(Self::call_c_monitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"unmonitor".p(),
            Some(Self::call_c_unmonitor_function_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"inspect".p(),
            Some(Self::call_c_inspect_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"copy".p(),
            Some(Self::call_c_copy_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"queryObjects".p(),
            Some(Self::call_c_query_objects_callback),
            SideEffectType::HasSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$_".p(),
            Some(Self::call_c_last_evaluation_result_callback),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$0".p(),
            Some(Self::call_c_inspected_object0),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$1".p(),
            Some(Self::call_c_inspected_object1),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$2".p(),
            Some(Self::call_c_inspected_object2),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$3".p(),
            Some(Self::call_c_inspected_object3),
            SideEffectType::HasNoSideEffect,
        );
        create_bound_function_property(
            context,
            command_line_api,
            data,
            c"$4".p(),
            Some(Self::call_c_inspected_object4),
            SideEffectType::HasNoSideEffect,
        );
        let object = self.m_inspector.client();
        ((*object.cast::<Ptr<V8InspectorClientVtable>>()).install_additional_command_line_api)(
            object.raw(),
            rt::same_bytes(context),
            rt::same_bytes(command_line_api),
        );
        command_line_api
    }
}

impl CommandLineAPIScope {
    pub unsafe extern "C" fn accessor_getter_callback_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
        Self::accessor_getter_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn accessor_setter_callback_c(p0: u64, p1: u64, p2: *const PropertyCallbackInfo<Boolean>) {
        Self::accessor_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }
}

impl CommandLineAPIScope {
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
                        Some(Self::accessor_getter_callback_c),
                        Some(Self::accessor_setter_callback_c),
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
}
