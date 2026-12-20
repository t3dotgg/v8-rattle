// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/inspected-context.cc, src/inspector/inspected-context.h

use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_inspector::V8ContextInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Destroy;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_primitive::{Int32, Integer};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{Delete, default_delete, make_shared_0_2, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_411_VALUE, source_location};
use crate::lib::unordered_map::{UnorderedMapInjectedScript, eq};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::logging::check;
use crate::src::copies::lib::memory::make_unique_context_collected_callbacks;
use crate::src::debug::debug_interface::{EphemeronTable, get_context_id, get_current_platform, set_context_id};
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_string16, to_v8_string};
use crate::src::inspector::v8_console::V8Console;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum V8InternalValueType {
    None,
    Entry,
    Scope,
    ScopeList,
    PrivateMethodList,
    PrivateMethod,
}

impl V8InternalValueType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::None as i32 || number > Self::PrivateMethod as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectedContext {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_context: Global<Context>,
    pub m_context_id: i32,
    pub m_context_group_id: i32,
    pub m_origin: String16,
    pub m_human_readable_name: String16,
    pub m_aux_data: String16,
    pub m_unique_id: V8DebuggerId,
    pub m_reported_session_ids: UnorderedSetI32EqualTo,
    pub m_injected_scripts: UnorderedMapInjectedScript,
    pub m_weak_callback_data: *mut WeakCallbackData,
    pub m_internal_objects: Global<EphemeronTable>,
}

impl InspectedContext {
    #[inline]
    pub unsafe fn context_id(this: *const Self) -> i32 { (*this).m_context_id }

    #[inline]
    pub unsafe fn context_group_id(this: *const Self) -> i32 { (*this).m_context_group_id }

    #[inline]
    pub unsafe fn origin(ret: *mut String16, this: *const Self) {
        *ret = String16::new_copy(&raw const (*this).m_origin);
    }

    #[inline]
    pub unsafe fn human_readable_name(ret: *mut String16, this: *const Self) {
        *ret = String16::new_copy(&raw const (*this).m_human_readable_name);
    }

    #[inline]
    pub unsafe fn unique_id(this: *const Self) -> V8DebuggerId { (*this).m_unique_id }

    #[inline]
    pub unsafe fn aux_data(ret: *mut String16, this: *const Self) {
        *ret = String16::new_copy(&raw const (*this).m_aux_data);
    }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }
}

/// ContextCollected callbacks may invoke JS which cannot run from inside the GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCollectedCallbacks {
    pub base: Task,
    pub data: unique_ptr<WeakCallbackData, default_delete<WeakCallbackData>>,
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCollectedCallbacksVtable {
    pub destroy: unsafe fn(*mut ContextCollectedCallbacks),
    pub delete: unsafe fn(*mut ContextCollectedCallbacks),
    pub run: unsafe fn(*mut ContextCollectedCallbacks),
}

#[cfg(not(feature = "libv8.so"))]
pub static CONTEXT_COLLECTED_CALLBACKS_VTABLE: rt::Const<(rt::VTable<ContextCollectedCallbacksVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextCollectedCallbacksVtable {
            destroy: ContextCollectedCallbacks::destroy,
            delete: |p0| unsafe {
                ContextCollectedCallbacks::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ContextCollectedCallbacks::run,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackData {
    pub m_context: *mut InspectedContext,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_group_id: i32,
    pub m_context_id: i32,
}

impl WeakCallbackData {
    #[inline]
    pub unsafe fn new(
        context: *mut InspectedContext,
        inspector: *mut V8InspectorImpl,
        group_id: i32,
        context_id: i32,
    ) -> Self {
        Self { m_context: context, m_inspector: inspector, m_group_id: group_id, m_context_id: context_id }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reset_context(data: *const WeakCallbackInfo<Self>) {
        // InspectedContext is alive here because weak handler is still alive.
        (*(*<WeakCallbackInfo<Self>>::get_parameter(data)).m_context).m_weak_callback_data =
            std::ptr::null_mut::<Self>();
        PersistentBase::<Context>::reset(
            &raw mut (*(*<WeakCallbackInfo<Self>>::get_parameter(data)).m_context).m_context.base,
        );
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                get_current_platform(),
                <WeakCallbackInfo<Self>>::get_isolate(data),
            ))
            .0
            .arrow(),
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<ContextCollectedCallbacks, default_delete<ContextCollectedCallbacks>>,
                ContextCollectedCallbacks,
            >(
                &mut rt::scoped(make_unique_context_collected_callbacks(<WeakCallbackInfo<Self>>::get_parameter(data)))
                    .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_411_VALUE.p() }),
        );
    }
}

impl ContextCollectedCallbacks {
    pub unsafe fn construct(this: *mut Self, data: *mut WeakCallbackData) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = rt::table!(CONTEXT_COLLECTED_CALLBACKS_VTABLE);
        (*this).data = unique_ptr::<WeakCallbackData, default_delete<WeakCallbackData>>::with_p(data);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ContextCollectedCallbacksVtable)).delete)(this) }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<WeakCallbackData, default_delete<WeakCallbackData>>::destroy_3(&raw mut (*this).data);
        Task::destroy(this as *mut Task);
    }
}

rt::forward!(ContextCollectedCallbacks as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ContextCollectedCallbacks {
    pub unsafe fn run(this: *mut Self) {
        V8InspectorImpl::context_collected(
            (*(*this).data.arrow()).m_inspector,
            (*(*this).data.arrow()).m_group_id,
            (*(*this).data.arrow()).m_context_id,
        );
    }
}

impl InspectedContext {
    #[cfg(not(feature = "libv8.so"))]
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
        PersistentBase::<Context>::set_weak_with_parameter::<WeakCallbackData>(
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

    pub unsafe fn destroy(this: *mut Self) {
        // If we destory InspectedContext before weak callback is invoked then we need
        // to delete data here.
        if !(*this).m_context.base.base.is_empty() {
            if !(*this).m_weak_callback_data.is_null() {
                rt::operator_delete((*this).m_weak_callback_data as *mut rt::c_void);
            }
        }
        Global::<EphemeronTable>::destroy(&raw mut (*this).m_internal_objects);
        UnorderedMapInjectedScript::destroy_2(&raw mut (*this).m_injected_scripts);
        UnorderedSetI32EqualTo::destroy(&raw mut (*this).m_reported_session_ids);
        String16::destroy(&raw mut (*this).m_aux_data);
        String16::destroy(&raw mut (*this).m_human_readable_name);
        String16::destroy(&raw mut (*this).m_origin);
        Global::<Context>::destroy(&raw mut (*this).m_context);
    }
}

rt::forward!(InspectedContext as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl InspectedContext {
    pub unsafe fn context_id_with_context(context: Local<Context>) -> i32 { get_context_id(context) }

    pub unsafe fn context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::get(&raw const (*this).m_context.base, Self::isolate(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { V8InspectorImpl::isolate((*this).m_inspector) }

    pub unsafe fn is_reported(this: *const Self, session_id: i32) -> bool {
        ne_hash_const_iterator::<i32, i32>(
            UnorderedSetI32EqualTo::find(&raw const (*this).m_reported_session_ids, &raw const session_id),
            UnorderedSetI32EqualTo::cend(&raw const (*this).m_reported_session_ids),
        )
    }

    pub unsafe fn set_reported(this: *mut Self, session_id: i32, reported: bool) {
        if reported {
            UnorderedSetI32EqualTo::insert_copy(&raw mut (*this).m_reported_session_ids, &raw const session_id);
        } else {
            UnorderedSetI32EqualTo::erase_k(&raw mut (*this).m_reported_session_ids, &raw const session_id);
        }
    }

    pub unsafe fn get_injected_script(this: *mut Self, session_id: i32) -> shared_ptr<InjectedScript> {
        let it = UnorderedMapInjectedScript::find_mut(&raw mut (*this).m_injected_scripts, &raw const session_id);
        if eq::<i32, shared_ptr<InjectedScript>>(
            it,
            UnorderedMapInjectedScript::end_mut(&raw mut (*this).m_injected_scripts),
        ) {
            <shared_ptr<InjectedScript>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            <shared_ptr<InjectedScript>>::new_copy((*it.arrow()).second)
        }
    }

    pub unsafe fn create_injected_script(this: *mut Self, session_id: i32) -> shared_ptr<InjectedScript> {
        let mut injected_script =
            make_shared_0_2::<*mut Self, i32, InjectedScript, *mut Self, *mut i32>(this, session_id);
        let _injected_script = rt::guard(&raw mut injected_script);
        check!(
            eq::<i32, shared_ptr<InjectedScript>>(
                UnorderedMapInjectedScript::find_mut(&raw mut (*this).m_injected_scripts, &raw const session_id),
                UnorderedMapInjectedScript::end_mut(&raw mut (*this).m_injected_scripts)
            ),
            c"m_injectedScripts.find(sessionId) == m_injectedScripts.end()"
        );
        <shared_ptr<InjectedScript>>::assign(
            UnorderedMapInjectedScript::index_copy(&raw mut (*this).m_injected_scripts, &raw const session_id),
            injected_script,
        );
        core::mem::forget(_injected_script);
        injected_script
    }

    pub unsafe fn discard_injected_script(this: *mut Self, session_id: i32) {
        UnorderedMapInjectedScript::erase_k(&raw mut (*this).m_injected_scripts, &raw const session_id);
    }

    pub unsafe fn add_internal_object(this: *mut Self, object: Local<Object>, type_: V8InternalValueType) -> bool {
        if (*this).m_internal_objects.base.base.is_empty() {
            PersistentBase::<EphemeronTable>::reset_with_isolate(
                &raw mut (*this).m_internal_objects.base,
                Self::isolate(this),
                &EphemeronTable::make(Self::isolate(this)),
            );
        }
        let new_map = EphemeronTable::set(
            Local::<EphemeronTable>::arrow(&PersistentBase::<EphemeronTable>::get(
                &raw const (*this).m_internal_objects.base,
                Self::isolate(this),
            )),
            Self::isolate(this),
            Local::<Value>::from_local_object(object),
            Local::<Value>::from_local_integer(Integer::make(Self::isolate(this), type_ as i32)),
        );
        PersistentBase::<EphemeronTable>::reset_with_isolate(
            &raw mut (*this).m_internal_objects.base,
            Self::isolate(this),
            &raw const new_map,
        );
        true
    }

    pub unsafe fn get_internal_type(this: *mut Self, object: Local<Object>) -> V8InternalValueType {
        if (*this).m_internal_objects.base.base.is_empty() {
            return V8InternalValueType::None;
        }
        let mut type_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &EphemeronTable::get(
                Local::<EphemeronTable>::arrow(&PersistentBase::<EphemeronTable>::get(
                    &raw const (*this).m_internal_objects.base,
                    Self::isolate(this),
                )),
                Self::isolate(this),
                Local::<Value>::from_local_object(object),
            ),
            &raw mut type_value,
        ) || !Value::is_uint32(Local::<Value>::arrow(&raw const type_value))
        {
            return V8InternalValueType::None;
        }
        V8InternalValueType::from_raw(Int32::value(Local::<Int32>::arrow(&type_value.as_int32())))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/inspected_context.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
