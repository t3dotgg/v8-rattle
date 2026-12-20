// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/inspected-context.cc, src/inspector/inspected-context.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_inspector::V8ContextInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_primitive::{Int32, Integer, String_};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__hash_table::__Cr_op_ne_T_T_abc4b;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, unique_ptr_WeakCallbackData};
use crate::lib::source_location::{__Cr_source_location___impl_value_bcdab, source_location};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_shared_ptr_InjectedScript};
use crate::lib::unordered_set::unordered_set_i32;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__memory::shared_ptr::make_shared_InjectedScript_d95f;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_ContextCollectedCallbacks_0;
use crate::src::debug::debug_interface::{EphemeronTable, GetContextId, GetCurrentPlatform, SetContextId};
use crate::src::inspector::injected_script::InjectedScript;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::string_util::{toString16, toV8String};
use crate::src::inspector::v8_console::V8Console;
use crate::src::inspector::v8_debugger_id::V8DebuggerId;
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;

// ContextCollected callbacks may invoke JS which cannot run from inside the GC.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectedContext_ContextCollectedCallbacks {
    pub base: Task,
    pub data_: unique_ptr_WeakCallbackData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectedContext_ContextCollectedCallbacks_vtable {
    pub destroy: unsafe fn(*mut InspectedContext_ContextCollectedCallbacks),
    pub delete: unsafe fn(*mut InspectedContext_ContextCollectedCallbacks),
    pub Run: unsafe fn(*mut InspectedContext_ContextCollectedCallbacks),
}

pub static InspectedContext_ContextCollectedCallbacks_VTABLE: rt::Const<(
    rt::VTable<InspectedContext_ContextCollectedCallbacks_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InspectedContext_ContextCollectedCallbacks_vtable {
        destroy: InspectedContext_ContextCollectedCallbacks::dtor,
        delete: |p0| unsafe {
            InspectedContext_ContextCollectedCallbacks::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: InspectedContext_ContextCollectedCallbacks::Run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectedContext_WeakCallbackData {
    pub m_context: *mut InspectedContext,
    pub m_inspector: *mut V8InspectorImpl,
    pub m_groupId: i32,
    pub m_contextId: i32,
}

impl InspectedContext_WeakCallbackData {
    #[inline]
    pub unsafe fn new(
        context: *mut InspectedContext,
        inspector: *mut V8InspectorImpl,
        groupId: i32,
        contextId: i32,
    ) -> Self {
        Self { m_context: context, m_inspector: inspector, m_groupId: groupId, m_contextId: contextId }
    }

    #[inline]
    pub unsafe fn resetContext(data: *const WeakCallbackInfo<Self, Self>) {
        // InspectedContext is alive here because weak handler is still alive.
        (*(*WeakCallbackInfo::<Self, Self>::GetParameter(data)).m_context).m_weakCallbackData =
            std::ptr::null_mut::<Self>();
        PersistentBase::<Context>::Reset(
            &raw mut (*(*WeakCallbackInfo::<Self, Self>::GetParameter(data)).m_context).m_context.base,
        );
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                GetCurrentPlatform(),
                WeakCallbackInfo::<Self, Self>::GetIsolate(data),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<InspectedContext_ContextCollectedCallbacks>(
                &mut rt::scoped(make_unique_ContextCollectedCallbacks_0(WeakCallbackInfo::<Self, Self>::GetParameter(
                    data,
                )))
                .0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bcdab.p() }),
        );
    }
}

impl InspectedContext_ContextCollectedCallbacks {
    pub unsafe fn ctor(this: *mut Self, data: *mut InspectedContext_WeakCallbackData) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const InspectedContext_ContextCollectedCallbacks_VTABLE.0.0.slots as *const rt::Table;
        (*this).data_ = unique_ptr_WeakCallbackData::new_165(data);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_WeakCallbackData::__Cr_dtor_e449d(&raw mut (*this).data_);
        Task::dtor(this as *mut Task);
    }

    pub unsafe fn Run(this: *mut Self) {
        V8InspectorImpl::contextCollected(
            (*(*this).data_.op_arrow()).m_inspector,
            (*(*this).data_.op_arrow()).m_groupId,
            (*(*this).data_.op_arrow()).m_contextId,
        );
    }
}

impl InspectedContext {
    pub unsafe fn ctor(this: *mut Self, inspector: *mut V8InspectorImpl, info: *const V8ContextInfo, contextId: i32) {
        (*this).m_inspector = inspector;
        (*this).m_context =
            Global::<Context>::new_Isolate_ptr_T_367(V8InspectorImpl::isolate(inspector), (*info).context);
        (*this).m_contextId = contextId;
        (*this).m_contextGroupId = (*info).contextGroupId;
        toString16(&raw mut (*this).m_origin, &raw const (*info).origin);
        toString16(&raw mut (*this).m_humanReadableName, &raw const (*info).humanReadableName);
        toString16(&raw mut (*this).m_auxData, &raw const (*info).auxData);
        (*this).m_uniqueId = V8DebuggerId::generate(inspector);
        (*this).m_reportedSessionIds = unordered_set_i32::new();
        (*this).m_injectedScripts = unordered_map_i32_shared_ptr_InjectedScript::new();
        (*this).m_internalObjects = Global::<EphemeronTable>::new();
        SetContextId((*info).context, contextId);
        (*this).m_weakCallbackData = rt::new_at(
            rt::operator_new(size_of::<InspectedContext_WeakCallbackData>()) as *mut InspectedContext_WeakCallbackData,
            InspectedContext_WeakCallbackData::new(
                this,
                (*this).m_inspector,
                (*this).m_contextGroupId,
                (*this).m_contextId,
            ),
        );
        PersistentBase::<Context>::SetWeak_T::<InspectedContext_WeakCallbackData>(
            &raw mut (*this).m_context.base,
            (*this).m_weakCallbackData,
            Some(InspectedContext_WeakCallbackData::resetContext),
            weak_callback_type::kParameter,
        );
        rt::local!(contextScope, Context_Scope);
        Context_Scope::ctor(contextScope, (*info).context);
        let _contextScope = rt::guard(contextScope);
        let _handleScope = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let global = Context::Global(Local::<Context>::op_arrow(&raw const (*info).context));
        let mut console = Local::<Value>::new();
        if {
            rt::temp!(t_2, String16);
            !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
                &Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&raw const global),
                    (*info).context,
                    Local::<Value>::new_T_373::<String_>(toV8String(V8InspectorImpl::isolate(inspector), {
                        String16::ctor_i8_ptr(t_2.p(), c"console".as_ptr());
                        t_2.live()
                    })),
                ),
                &raw mut console,
            ) || !Value::IsObject(Local::<Value>::op_arrow(&raw const console))
        } {
            return;
        }
        V8Console::installAsyncStackTaggingAPI(
            V8InspectorImpl::console((*this).m_inspector),
            (*info).context,
            console.v8_As_const_432_fa655::<Object>(),
        );
        if (*info).hasMemoryOnConsole {
            V8Console::installMemoryGetter(
                V8InspectorImpl::console((*this).m_inspector),
                (*info).context,
                console.v8_As_const_432_fa655::<Object>(),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        // If we destory InspectedContext before weak callback is invoked then we need
        // to delete data here.
        if !(*this).m_context.base.base.IsEmpty() {
            if !(*this).m_weakCallbackData.is_null() {
                rt::operator_delete((*this).m_weakCallbackData as *mut rt::c_void);
            }
        }
        Global::<EphemeronTable>::dtor(&raw mut (*this).m_internalObjects);
        unordered_map_i32_shared_ptr_InjectedScript::__Cr_dtor_30203(&raw mut (*this).m_injectedScripts);
        unordered_set_i32::__Cr_dtor_eee2f(&raw mut (*this).m_reportedSessionIds);
        String16::dtor(&raw mut (*this).m_auxData);
        String16::dtor(&raw mut (*this).m_humanReadableName);
        String16::dtor(&raw mut (*this).m_origin);
        Global::<Context>::dtor(&raw mut (*this).m_context);
    }

    // static
    pub unsafe fn contextId_Local_Context(context: Local<Context>) -> i32 { GetContextId(context) }

    pub unsafe fn context(this: *const Self) -> Local<Context> {
        PersistentBase::<Context>::Get(&raw const (*this).m_context.base, Self::isolate(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { V8InspectorImpl::isolate((*this).m_inspector) }

    pub unsafe fn isReported(this: *const Self, sessionId: i32) -> bool {
        __Cr_op_ne_T_T_abc4b::<i32, i32>(
            unordered_set_i32::find_i32_ref_const(&raw const (*this).m_reportedSessionIds, &raw const sessionId),
            unordered_set_i32::cend(&raw const (*this).m_reportedSessionIds),
        )
    }

    pub unsafe fn setReported(this: *mut Self, sessionId: i32, reported: bool) {
        if reported {
            unordered_set_i32::__Cr_insert_i32_ref_e32f5(&raw mut (*this).m_reportedSessionIds, &raw const sessionId);
        } else {
            unordered_set_i32::erase_i32_ref(&raw mut (*this).m_reportedSessionIds, &raw const sessionId);
        }
    }

    pub unsafe fn getInjectedScript(
        this: *mut Self,
        sessionId: i32,
    ) -> shared_ptr<InjectedScript, *mut InjectedScript> {
        let it = unordered_map_i32_shared_ptr_InjectedScript::__Cr_find_i32_ref_9cb8f(
            &raw mut (*this).m_injectedScripts,
            &raw const sessionId,
        );
        if __Cr_op_eq_T_T_95895::<i32, shared_ptr<InjectedScript, *mut InjectedScript>>(
            it,
            unordered_map_i32_shared_ptr_InjectedScript::end(&raw mut (*this).m_injectedScripts),
        ) {
            shared_ptr::<InjectedScript, *mut InjectedScript>::__Cr_new_mutrtcvoid_870db(
                std::ptr::null_mut::<rt::c_void>(),
            )
        } else {
            shared_ptr::<InjectedScript, *mut InjectedScript>::__Cr_new_T_d58d3((*it.op_arrow()).second)
        }
    }

    pub unsafe fn createInjectedScript(
        this: *mut Self,
        sessionId: i32,
    ) -> shared_ptr<InjectedScript, *mut InjectedScript> {
        let mut injectedScript = make_shared_InjectedScript_d95f(this, sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        rt::check!(
            __Cr_op_eq_T_T_95895::<i32, shared_ptr<InjectedScript, *mut InjectedScript>>(
                unordered_map_i32_shared_ptr_InjectedScript::__Cr_find_i32_ref_9cb8f(
                    &raw mut (*this).m_injectedScripts,
                    &raw const sessionId
                ),
                unordered_map_i32_shared_ptr_InjectedScript::end(&raw mut (*this).m_injectedScripts)
            ),
            V8_Fatal,
            c"m_injectedScripts.find(sessionId) == m_injectedScripts.end()"
        );
        shared_ptr::<InjectedScript, *mut InjectedScript>::__Cr_op_assign_T_ad9e7(
            unordered_map_i32_shared_ptr_InjectedScript::__Cr_op_index_i32_ref_40bc1(
                &raw mut (*this).m_injectedScripts,
                &raw const sessionId,
            ),
            injectedScript,
        );
        core::mem::forget(_injectedScript);
        injectedScript
    }

    pub unsafe fn discardInjectedScript(this: *mut Self, sessionId: i32) {
        unordered_map_i32_shared_ptr_InjectedScript::__Cr_erase_i32_ref_04f3d(
            &raw mut (*this).m_injectedScripts,
            &raw const sessionId,
        );
    }

    pub unsafe fn addInternalObject(this: *mut Self, object: Local<Object>, type_: V8InternalValueType) -> bool {
        if (*this).m_internalObjects.base.base.IsEmpty() {
            PersistentBase::<EphemeronTable>::v8_Reset_Isolate_ptr_T_465_379b9(
                &raw mut (*this).m_internalObjects.base,
                Self::isolate(this),
                &EphemeronTable::New(Self::isolate(this)),
            );
        }
        let new_map = EphemeronTable::Set(
            Local::<EphemeronTable>::op_arrow(&PersistentBase::<EphemeronTable>::Get(
                &raw const (*this).m_internalObjects.base,
                Self::isolate(this),
            )),
            Self::isolate(this),
            Local::<Value>::new_T_373::<Object>(object),
            Local::<Value>::new_T_373::<Integer>(Integer::New(Self::isolate(this), type_)),
        );
        PersistentBase::<EphemeronTable>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).m_internalObjects.base,
            Self::isolate(this),
            &raw const new_map,
        );
        true
    }

    pub unsafe fn getInternalType(this: *mut Self, object: Local<Object>) -> V8InternalValueType {
        if (*this).m_internalObjects.base.base.IsEmpty() {
            return v8_internal_value_type::kNone;
        }
        let mut typeValue = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &EphemeronTable::Get(
                Local::<EphemeronTable>::op_arrow(&PersistentBase::<EphemeronTable>::Get(
                    &raw const (*this).m_internalObjects.base,
                    Self::isolate(this),
                )),
                Self::isolate(this),
                Local::<Value>::new_T_373::<Object>(object),
            ),
            &raw mut typeValue,
        ) || !Value::IsUint32(Local::<Value>::op_arrow(&raw const typeValue))
        {
            return v8_internal_value_type::kNone;
        }
        Int32::Value(Local::<Int32>::op_arrow(&typeValue.v8_As_const_432_fa655::<Int32>()))
    }
}

pub type V8InternalValueType = i32;
pub mod v8_internal_value_type {
    pub const kNone: i32 = 0;
    pub const kEntry: i32 = 1;
    pub const kScope: i32 = 2;
    pub const kScopeList: i32 = 3;
    pub const kPrivateMethodList: i32 = 4;
    pub const kPrivateMethod: i32 = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InspectedContext {
    pub m_inspector: *mut V8InspectorImpl,
    pub m_context: Global<Context>,
    pub m_contextId: i32,
    pub m_contextGroupId: i32,
    pub m_origin: String16,
    pub m_humanReadableName: String16,
    pub m_auxData: String16,
    pub m_uniqueId: V8DebuggerId,
    pub m_reportedSessionIds: unordered_set_i32,
    pub m_injectedScripts: unordered_map_i32_shared_ptr_InjectedScript,
    pub m_weakCallbackData: *mut InspectedContext_WeakCallbackData,
    pub m_internalObjects: Global<EphemeronTable>,
}

impl InspectedContext {
    #[inline]
    pub unsafe fn contextId(this: *const Self) -> i32 { (*this).m_contextId }

    #[inline]
    pub unsafe fn contextGroupId(this: *const Self) -> i32 { (*this).m_contextGroupId }

    #[inline]
    pub unsafe fn origin(ret: *mut String16, this: *const Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_origin);
    }

    #[inline]
    pub unsafe fn humanReadableName(ret: *mut String16, this: *const Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_humanReadableName);
    }

    #[inline]
    pub unsafe fn uniqueId(this: *const Self) -> V8DebuggerId { (*this).m_uniqueId }

    #[inline]
    pub unsafe fn auxData(ret: *mut String16, this: *const Self) {
        String16::v8_inspector_ctor_String16_ref_58ce5(ret, &raw const (*this).m_auxData);
    }

    #[inline]
    pub unsafe fn inspector(this: *const Self) -> *mut V8InspectorImpl { (*this).m_inspector }
}
