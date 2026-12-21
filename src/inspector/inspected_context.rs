// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/inspected-context.cc, src/inspector/inspected-context.h

use std::ptr;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_inspector::V8ContextInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_platform::Task;
use crate::include::v8_primitive::Integer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::memory::{default_delete, make_shared_with_2_args, shared_ptr, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_307_VALUE, source_location};
use crate::lib::unordered_map::{UnorderedMapInjectedScript, eq};
use crate::lib::unordered_set::UnorderedSetI32EqualTo;
use crate::src::base::logging::check;
use crate::src::copies::lib::memory::make_unique_context_collected_callbacks;
use crate::src::debug::debug_interface::{EphemeronTable, get_context_id, get_current_platform, set_context_id};
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{to_string16, to_v8_string};
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use rt::{Place as _, Ptr, Text as _};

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
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_context: Global<Context>,
    pub m_context_id: i32,
    pub m_context_group_id: i32,
    pub m_origin: String16,
    pub m_human_readable_name: String16,
    pub m_aux_data: String16,
    pub m_unique_id: V8DebuggerId,
    pub m_reported_session_ids: UnorderedSetI32EqualTo,
    pub m_injected_scripts: UnorderedMapInjectedScript,
    pub m_weak_callback_data: Ptr<WeakCallbackData>,
    pub m_internal_objects: Global<EphemeronTable>,
}

impl InspectedContext {
    #[inline]
    pub unsafe fn context_id(&self) -> i32 { self.m_context_id }

    #[inline]
    pub unsafe fn context_group_id(&self) -> i32 { self.m_context_group_id }

    #[inline]
    pub unsafe fn origin(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_origin.p()); }

    #[inline]
    pub unsafe fn human_readable_name(&self, ret: Ptr<String16>) {
        *ret.m() = String16::new_copy(self.m_human_readable_name.p());
    }

    #[inline]
    pub unsafe fn unique_id(&self) -> V8DebuggerId { self.m_unique_id }

    #[inline]
    pub unsafe fn aux_data(&self, ret: Ptr<String16>) { *ret.m() = String16::new_copy(self.m_aux_data.p()); }

    #[inline]
    pub unsafe fn inspector(&self) -> Ptr<V8InspectorImpl> { self.m_inspector }
}

/// ContextCollected callbacks may invoke JS which cannot run from inside the GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextCollectedCallbacks {
    pub base: Task,
    pub data: unique_ptr<WeakCallbackData, default_delete<WeakCallbackData>>,
}

rt::derives!(ContextCollectedCallbacks, base: Task);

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
        type_info: ptr::null(),
        slots: ContextCollectedCallbacksVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackData {
    pub m_context: Ptr<InspectedContext>,
    pub m_inspector: Ptr<V8InspectorImpl>,
    pub m_group_id: i32,
    pub m_context_id: i32,
}

impl WeakCallbackData {
    #[inline]
    pub unsafe fn new(
        context: Ptr<InspectedContext>,
        inspector: Ptr<V8InspectorImpl>,
        group_id: i32,
        context_id: i32,
    ) -> Self {
        Self { m_context: context, m_inspector: inspector, m_group_id: group_id, m_context_id: context_id }
    }

    #[inline]
    pub unsafe fn reset_context(data: Ptr<WeakCallbackInfo<Self>>) {
        // InspectedContext is alive here because weak handler is still alive.
        data.get_parameter().m_context.m().m_weak_callback_data = Ptr::null();
        data.get_parameter().m_context.m_context.reset();
        rt::scoped(get_current_platform().get_foreground_task_runner(data.get_isolate())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_context_collected_callbacks(data.get_parameter())).0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_307_VALUE.p() }),
        );
    }

    pub unsafe fn reset_context_plain(p0: *const WeakCallbackInfo<Self>) { Self::reset_context(Ptr::new(p0)) }
}

impl ContextCollectedCallbacks {
    pub unsafe fn construct(&self, data: Ptr<WeakCallbackData>) {
        *self.p().cast::<Task>().m() = Task::new();
        self.m().vptr = Ptr::new(rt::table!(CONTEXT_COLLECTED_CALLBACKS_VTABLE));
        self.m().data = unique_ptr::<WeakCallbackData, default_delete<WeakCallbackData>>::with_ptr(data);
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ContextCollectedCallbacksVtable>>()).delete)(self.p().raw()) }

    pub unsafe fn destroy(&self) {
        self.data.destroy_2();
        Task::destroy(self);
    }

    pub unsafe fn run(&self) { self.data.m_inspector.context_collected(self.data.m_group_id, self.data.m_context_id); }
}

impl InspectedContext {
    #[cfg(not(feature = "libv8.so"))]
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
        self.m_context.set_weak_with_parameter::<WeakCallbackData>(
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

    pub unsafe fn destroy(&self) {
        // If we destory InspectedContext before weak callback is invoked then we need
        // to delete data here.
        if !self.m_context.is_empty() {
            if !self.m_weak_callback_data.is_null() {
                rt::operator_delete(self.m_weak_callback_data.cast::<rt::c_void>());
            }
        }
        self.m_internal_objects.destroy();
        self.m_injected_scripts.destroy();
        self.m_reported_session_ids.destroy();
        self.m_aux_data.destroy();
        self.m_human_readable_name.destroy();
        self.m_origin.destroy();
        self.m_context.destroy();
    }

    pub unsafe fn context_id_with_context(context: Local<Context>) -> i32 { get_context_id(context) }

    pub unsafe fn context(&self) -> Local<Context> { self.m_context.get(self.isolate()) }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.m_inspector.isolate() }

    pub unsafe fn is_reported(&self, session_id: i32) -> bool {
        ne_hash_const_iterator(self.m_reported_session_ids.find(session_id.p()), self.m_reported_session_ids.cend())
    }

    pub unsafe fn set_reported(&self, session_id: i32, reported: bool) {
        if reported {
            self.m_reported_session_ids.insert_copy(session_id.p());
        } else {
            self.m_reported_session_ids.erase_value(session_id.p());
        }
    }

    pub unsafe fn get_injected_script(&self, session_id: i32) -> shared_ptr<InjectedScript> {
        let it = self.m_injected_scripts.find_mut_3(session_id.p());
        if eq(it, self.m_injected_scripts.end_mut()) {
            <shared_ptr<InjectedScript>>::from_ptrrtcvoid(Ptr::null())
        } else {
            shared_ptr::new_copy(it.second)
        }
    }

    pub unsafe fn create_injected_script(&self, session_id: i32) -> shared_ptr<InjectedScript> {
        let mut injected_script = make_shared_with_2_args::<InjectedScript, _, _, _, _>(self.p(), session_id);
        let _injected_script = rt::guard(injected_script.p());
        check!(
            eq(self.m_injected_scripts.find_mut_3(session_id.p()), self.m_injected_scripts.end_mut()),
            c"m_injectedScripts.find(sessionId) == m_injectedScripts.end()"
        );
        self.m_injected_scripts.index_copy(session_id.p()).assign(injected_script);
        core::mem::forget(_injected_script);
        injected_script
    }

    pub unsafe fn discard_injected_script(&self, session_id: i32) {
        self.m_injected_scripts.erase_value_2(session_id.p());
    }

    pub unsafe fn add_internal_object(&self, object: Local<Object>, type_: V8InternalValueType) -> bool {
        if self.m_internal_objects.is_empty() {
            self.m_internal_objects
                .reset_with_isolate(self.isolate(), Ptr::to(&mut EphemeronTable::make(self.isolate())));
        }
        let new_map = self.m_internal_objects.get(self.isolate()).set(
            self.isolate(),
            Local::from_local_object(object),
            Local::from_local_integer(Integer::make(self.isolate(), type_ as i32)),
        );
        self.m_internal_objects.reset_with_isolate(self.isolate(), new_map.p());
        true
    }

    pub unsafe fn get_internal_type(&self, object: Local<Object>) -> V8InternalValueType {
        if self.m_internal_objects.is_empty() {
            return V8InternalValueType::None;
        }
        let mut type_value = Local::<Value>::new();
        if !self
            .m_internal_objects
            .get(self.isolate())
            .get(self.isolate(), Local::from_local_object(object))
            .to_local(type_value.p())
            || !type_value.is_uint32()
        {
            return V8InternalValueType::None;
        }
        V8InternalValueType::from_raw(type_value.as_int32().value())
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/inspected_context.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
