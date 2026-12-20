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

unsafe extern "C" fn context_collected_callbacks_vtable_destroy(p0: *mut ContextCollectedCallbacks) {
    ContextCollectedCallbacks::destroy(p0)
}

unsafe extern "C" fn context_collected_callbacks_vtable_delete(p0: *mut ContextCollectedCallbacks) {
    ContextCollectedCallbacks::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn context_collected_callbacks_vtable_run(p0: *mut ContextCollectedCallbacks) {
    ContextCollectedCallbacks::run(p0)
}

pub static CONTEXT_COLLECTED_CALLBACKS_VTABLE: rt::Const<(rt::VTable<ContextCollectedCallbacksVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextCollectedCallbacksVtable {
            destroy: context_collected_callbacks_vtable_destroy,
            delete: context_collected_callbacks_vtable_delete,
            run: context_collected_callbacks_vtable_run,
        },
    },));

impl WeakCallbackData {
    #[inline]
    pub unsafe fn reset_context(data: *const WeakCallbackInfo<Self>) {
        // InspectedContext is alive here because weak handler is still alive.
        (*(*WeakCallbackInfo::<Self>::get_parameter(data)).m_context).m_weak_callback_data =
            std::ptr::null_mut::<Self>();
        PersistentBase::<Context>::reset(
            &raw mut (*(*WeakCallbackInfo::<Self>::get_parameter(data)).m_context).m_context.base,
        );
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                get_current_platform(),
                WeakCallbackInfo::<Self>::get_isolate(data),
            ))
            .0
            .arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>,
                ContextCollectedCallbacks,
            >(
                &mut rt::scoped(make_unique_context_collected_callbacks(WeakCallbackInfo::<Self>::get_parameter(data)))
                    .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_411_VALUE.p() }),
        );
    }
}

impl InspectedContext {
    pub unsafe fn construct(
        this: *mut Self,
        inspector: *mut V8InspectorImpl,
        info: *const V8ContextInfo,
        context_id: i32,
    ) {
        (*this).m_inspector = inspector;
        (*this).m_context = Global::<Context>::with_isolate(V8InspectorImpl::isolate(inspector), (*info).context);
        (*this).m_context_id = context_id;
        (*this).m_context_group_id = (*info).context_group_id;
        to_string16(&raw mut (*this).m_origin, &raw const (*info).origin);
        to_string16(&raw mut (*this).m_human_readable_name, &raw const (*info).human_readable_name);
        to_string16(&raw mut (*this).m_aux_data, &raw const (*info).aux_data);
        (*this).m_unique_id = V8DebuggerId::generate(inspector);
        (*this).m_reported_session_ids = UnorderedSetI32EqualTo::new();
        (*this).m_injected_scripts = UnorderedMapInjectedScript::new();
        (*this).m_internal_objects = Global::<EphemeronTable>::new();
        set_context_id((*info).context, context_id);
        (*this).m_weak_callback_data = rt::new_at(
            rt::operator_new(size_of::<WeakCallbackData>()) as *mut WeakCallbackData,
            WeakCallbackData::new(this, (*this).m_inspector, (*this).m_context_group_id, (*this).m_context_id),
        );
        PersistentBase::<Context>::set_weak_with_parameter(
            &raw mut (*this).m_context.base,
            (*this).m_weak_callback_data,
            Some(WeakCallbackData::reset_context),
            WeakCallbackType::Parameter,
        );
        rt::object!(context_scope = ContextScope::construct((*info).context));
        let _handle_scope = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let global = Context::global(Local::<Context>::arrow(&raw const (*info).context));
        let mut console = Local::<Value>::new();
        if {
            rt::temp!(t, String16);
            !MaybeLocal::<Value>::to_local(
                &Object::get(
                    Local::<Object>::arrow(&raw const global),
                    (*info).context,
                    Local::<Value>::from_local(to_v8_string(V8InspectorImpl::isolate(inspector), {
                        String16::construct_from_str(t.p(), c"console".as_ptr());
                        t.live()
                    })),
                ),
                &raw mut console,
            ) || !Value::is_object(Local::<Value>::arrow(&raw const console))
        } {
            return;
        }
        V8Console::install_async_stack_tagging_api(
            V8InspectorImpl::console((*this).m_inspector),
            (*info).context,
            console.as_(),
        );
        if (*info).has_memory_on_console {
            V8Console::install_memory_getter(
                V8InspectorImpl::console((*this).m_inspector),
                (*info).context,
                console.as_(),
            );
        }
    }
}
