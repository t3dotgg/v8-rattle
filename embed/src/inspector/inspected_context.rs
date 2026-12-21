// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/inspected-context.cc, src/inspector/inspected-context.h
// What libv8.so has in another form than src/inspector/inspected_context.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCollectedCallbacksVtable {
    pub destroy: unsafe extern "C" fn(*mut ContextCollectedCallbacks),
    pub delete: unsafe extern "C" fn(*mut ContextCollectedCallbacks),
    pub run: unsafe extern "C" fn(*mut ContextCollectedCallbacks),
}

unsafe extern "C" fn context_collected_callbacks_vtable_destroy(p0: *mut ContextCollectedCallbacks) { (*p0).destroy() }

unsafe extern "C" fn context_collected_callbacks_vtable_delete(p0: *mut ContextCollectedCallbacks) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn context_collected_callbacks_vtable_run(p0: *mut ContextCollectedCallbacks) { (*p0).run() }

pub static CONTEXT_COLLECTED_CALLBACKS_VTABLE: rt::Const<(rt::VTable<ContextCollectedCallbacksVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextCollectedCallbacksVtable {
            destroy: context_collected_callbacks_vtable_destroy,
            delete: context_collected_callbacks_vtable_delete,
            run: context_collected_callbacks_vtable_run,
        },
    },));

impl InspectedContext {
    pub unsafe fn construct(&self, inspector: Ptr<V8InspectorImpl>, info: Ptr<V8ContextInfo>, context_id: i32) {
        self.m().m_inspector = inspector;
        self.m().m_context = Global::with_isolate(inspector.isolate(), info.context);
        self.m().m_context_id = context_id;
        self.m().m_context_group_id = info.context_group_id;
        to_string16(self.m_origin.p(), info.origin.p());
        to_string16(self.m_human_readable_name.p(), info.human_readable_name.p());
        to_string16(self.m_aux_data.p(), info.aux_data.p());
        self.m().m_unique_id = V8DebuggerId::generate(inspector);
        self.m().m_reported_session_ids = UnorderedSetI32EqualTo::new();
        self.m().m_injected_scripts = UnorderedMapInjectedScript::new();
        self.m().m_internal_objects = Global::<EphemeronTable>::new();
        set_context_id(info.context, context_id);
        self.m().m_weak_callback_data = rt::new_at(
            rt::operator_new(size_of::<WeakCallbackData>()).cast::<WeakCallbackData>(),
            WeakCallbackData::new(self.p(), self.m_inspector, self.m_context_group_id, self.m_context_id),
        );
        self.m_context.set_weak_with_parameter(
            self.m_weak_callback_data,
            Some(WeakCallbackData::reset_context_plain),
            WeakCallbackType::Parameter,
        );
        rt::object!(context_scope = ContextScope::construct(info.context));
        let _handle_scope = rt::scoped(HandleScope::new(inspector.isolate()));
        let global = info.context.global();
        let mut console = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !global
                .get(
                    info.context,
                    Local::from_local(to_v8_string(inspector.isolate(), {
                        t.p().construct_from_str(c"console".p());
                        t.live()
                    })),
                )
                .to_local(console.p())
                || !console.is_object()
        } {
            return;
        }
        self.m_inspector.console().install_async_stack_tagging_api(info.context, console.as_());
        if info.has_memory_on_console {
            self.m_inspector.console().install_memory_getter(info.context, console.as_());
        }
    }
}
