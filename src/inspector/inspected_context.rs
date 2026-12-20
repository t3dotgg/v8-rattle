// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/inspected-context.cc, src/inspector/inspected-context.h

use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_inspector::V8ContextInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Context, Local_EphemeronTable, Local_Int32, Local_Object, Local_Value, MaybeLocal_Value,
};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{
    Global_Context, Global_EphemeronTable, PersistentBase_Context, PersistentBase_EphemeronTable,
};
use crate::include::v8_platform::{Platform, Task, TaskRunner};
use crate::include::v8_primitive::{Int32, Integer};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo_WeakCallbackData, weak_callback_type};
use crate::lib::__memory::shared_ptr::{make_shared_InjectedScript_d95f, shared_ptr_InjectedScript};
use crate::lib::source_location::{__Cr_source_location___impl_value_bcdab, source_location};
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__hash_table::op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_b744, unique_ptr_WeakCallbackData,
};
use crate::src::copies::lib::unordered_map::{
    op_eq___hash_map_iterator_41e0_ref, unordered_map_i32_shared_ptr_InjectedScript,
};
use crate::src::copies::lib::unordered_set::unordered_set_i32;
use crate::src::debug::debug_interface::{EphemeronTable, GetContextId, GetCurrentPlatform, SetContextId};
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
    pub unsafe fn resetContext(data: *const WeakCallbackInfo_WeakCallbackData) {
        // InspectedContext is alive here because weak handler is still alive.
        (*(*WeakCallbackInfo_WeakCallbackData::GetParameter(data)).m_context).m_weakCallbackData =
            std::ptr::null_mut::<Self>();
        PersistentBase_Context::Reset(
            &raw mut (*(*WeakCallbackInfo_WeakCallbackData::GetParameter(data)).m_context).m_context.base,
        );
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                GetCurrentPlatform(),
                WeakCallbackInfo_WeakCallbackData::GetIsolate(data),
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::new_3067(
                &mut rt::scoped(make_unique_b744(WeakCallbackInfo_WeakCallbackData::GetParameter(data))).0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_bcdab.p() }),
        );
    }
}

impl InspectedContext_ContextCollectedCallbacks {
    pub unsafe fn ctor(this: *mut Self, data: *mut InspectedContext_WeakCallbackData) {
        *(this as *mut Task) = Task::new();
        (*this).base.vptr = &raw const InspectedContext_ContextCollectedCallbacks_VTABLE.0.0.slots as *const rt::Table;
        (*this).data_ = unique_ptr_WeakCallbackData::new_2d0d(data);
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_WeakCallbackData::dtor(&raw mut (*this).data_);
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
        (*this).m_context = Global_Context::new_Context(V8InspectorImpl::isolate(inspector), (*info).context);
        (*this).m_contextId = contextId;
        (*this).m_contextGroupId = (*info).contextGroupId;
        toString16(&raw mut (*this).m_origin, &raw const (*info).origin);
        toString16(&raw mut (*this).m_humanReadableName, &raw const (*info).humanReadableName);
        toString16(&raw mut (*this).m_auxData, &raw const (*info).auxData);
        (*this).m_uniqueId = V8DebuggerId::generate(inspector);
        (*this).m_reportedSessionIds = unordered_set_i32::new();
        (*this).m_injectedScripts = unordered_map_i32_shared_ptr_InjectedScript::new();
        (*this).m_internalObjects = Global_EphemeronTable::new();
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
        PersistentBase_Context::SetWeak_WeakCallbackData(
            &raw mut (*this).m_context.base,
            (*this).m_weakCallbackData,
            Some(InspectedContext_WeakCallbackData::resetContext),
            weak_callback_type::kParameter,
        );
        let mut contextScope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut contextScope, (*info).context);
        let _contextScope = rt::guard(&raw mut contextScope);
        let _handleScope = rt::scoped(HandleScope::new(V8InspectorImpl::isolate(inspector)));
        let global = Context::Global(Local_Context::op_arrow(&raw const (*info).context));
        let mut console = Local_Value::new();
        if {
            rt::temp!(t_2, String16);
            !MaybeLocal_Value::ToLocal_Value(
                &Object::Get_Local_Context_Local_Value(
                    Local_Object::op_arrow(&raw const global),
                    (*info).context,
                    Local_Value::new_String_(toV8String(V8InspectorImpl::isolate(inspector), {
                        String16::ctor_i8_ptr(t_2.p(), c"console".as_ptr());
                        t_2.live()
                    })),
                ),
                &raw mut console,
            ) || !Value::IsObject(Local_Value::op_arrow(&raw const console))
        } {
            return;
        }
        V8Console::installAsyncStackTaggingAPI(
            V8InspectorImpl::console((*this).m_inspector),
            (*info).context,
            console.As_Object(),
        );
        if (*info).hasMemoryOnConsole {
            V8Console::installMemoryGetter(
                V8InspectorImpl::console((*this).m_inspector),
                (*info).context,
                console.As_Object(),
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
        Global_EphemeronTable::dtor(&raw mut (*this).m_internalObjects);
        unordered_map_i32_shared_ptr_InjectedScript::dtor(&raw mut (*this).m_injectedScripts);
        unordered_set_i32::dtor(&raw mut (*this).m_reportedSessionIds);
        String16::dtor(&raw mut (*this).m_auxData);
        String16::dtor(&raw mut (*this).m_humanReadableName);
        String16::dtor(&raw mut (*this).m_origin);
        Global_Context::dtor(&raw mut (*this).m_context);
    }

    // static
    pub unsafe fn contextId_Local_Context(context: Local_Context) -> i32 { GetContextId(context) }

    pub unsafe fn context(this: *const Self) -> Local_Context {
        PersistentBase_Context::Get(&raw const (*this).m_context.base, Self::isolate(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { V8InspectorImpl::isolate((*this).m_inspector) }

    pub unsafe fn isReported(this: *const Self, sessionId: i32) -> bool {
        op_ne___hash_const_iterator___hash_node_i32_void_ptr_ptr_ref(
            unordered_set_i32::find_const(&raw const (*this).m_reportedSessionIds, &raw const sessionId),
            unordered_set_i32::cend(&raw const (*this).m_reportedSessionIds),
        )
    }

    pub unsafe fn setReported(this: *mut Self, sessionId: i32, reported: bool) {
        if reported {
            unordered_set_i32::__Cr_insert_i32_ref_e32f5(&raw mut (*this).m_reportedSessionIds, &raw const sessionId);
        } else {
            unordered_set_i32::erase(&raw mut (*this).m_reportedSessionIds, &raw const sessionId);
        }
    }

    pub unsafe fn getInjectedScript(this: *mut Self, sessionId: i32) -> shared_ptr_InjectedScript {
        let it =
            unordered_map_i32_shared_ptr_InjectedScript::find(&raw mut (*this).m_injectedScripts, &raw const sessionId);
        if op_eq___hash_map_iterator_41e0_ref(
            it,
            unordered_map_i32_shared_ptr_InjectedScript::end(&raw mut (*this).m_injectedScripts),
        ) {
            shared_ptr_InjectedScript::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
        } else {
            shared_ptr_InjectedScript::__Cr_new_shared_ptr_InjectedScript_ref_a46bb((*it.op_arrow()).second)
        }
    }

    pub unsafe fn createInjectedScript(this: *mut Self, mut sessionId: i32) -> shared_ptr_InjectedScript {
        let mut injectedScript = make_shared_InjectedScript_d95f(&mut { this }, &raw mut sessionId);
        let _injectedScript = rt::guard(&raw mut injectedScript);
        rt::check!(
            op_eq___hash_map_iterator_41e0_ref(
                unordered_map_i32_shared_ptr_InjectedScript::find(
                    &raw mut (*this).m_injectedScripts,
                    &raw const sessionId
                ),
                unordered_map_i32_shared_ptr_InjectedScript::end(&raw mut (*this).m_injectedScripts)
            ),
            V8_Fatal,
            c"m_injectedScripts.find(sessionId) == m_injectedScripts.end()"
        );
        shared_ptr_InjectedScript::__Cr_op_assign_shared_ptr_InjectedScript_ref_3244e(
            unordered_map_i32_shared_ptr_InjectedScript::op_index(
                &raw mut (*this).m_injectedScripts,
                &raw const sessionId,
            ),
            injectedScript,
        );
        _injectedScript.forget();
        injectedScript
    }

    pub unsafe fn discardInjectedScript(this: *mut Self, sessionId: i32) {
        unordered_map_i32_shared_ptr_InjectedScript::erase(&raw mut (*this).m_injectedScripts, &raw const sessionId);
    }

    pub unsafe fn addInternalObject(this: *mut Self, object: Local_Object, type_: V8InternalValueType) -> bool {
        if (*this).m_internalObjects.base.base.IsEmpty() {
            PersistentBase_EphemeronTable::Reset_EphemeronTable(
                &raw mut (*this).m_internalObjects.base,
                Self::isolate(this),
                &EphemeronTable::New(Self::isolate(this)),
            );
        }
        let new_map = EphemeronTable::Set(
            Local_EphemeronTable::op_arrow(&PersistentBase_EphemeronTable::Get(
                &raw const (*this).m_internalObjects.base,
                Self::isolate(this),
            )),
            Self::isolate(this),
            Local_Value::new_Object(object),
            Local_Value::new_Integer(Integer::New(Self::isolate(this), type_)),
        );
        PersistentBase_EphemeronTable::Reset_EphemeronTable(
            &raw mut (*this).m_internalObjects.base,
            Self::isolate(this),
            &raw const new_map,
        );
        true
    }

    pub unsafe fn getInternalType(this: *mut Self, object: Local_Object) -> V8InternalValueType {
        if (*this).m_internalObjects.base.base.IsEmpty() {
            return v8_internal_value_type::kNone;
        }
        let mut typeValue = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &EphemeronTable::Get(
                Local_EphemeronTable::op_arrow(&PersistentBase_EphemeronTable::Get(
                    &raw const (*this).m_internalObjects.base,
                    Self::isolate(this),
                )),
                Self::isolate(this),
                Local_Value::new_Object(object),
            ),
            &raw mut typeValue,
        ) || !Value::IsUint32(Local_Value::op_arrow(&raw const typeValue))
        {
            return v8_internal_value_type::kNone;
        }
        Int32::Value(Local_Int32::op_arrow(&typeValue.As_Int32()))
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
    pub m_context: Global_Context,
    pub m_contextId: i32,
    pub m_contextGroupId: i32,
    pub m_origin: String16,
    pub m_humanReadableName: String16,
    pub m_auxData: String16,
    pub m_uniqueId: V8DebuggerId,
    pub m_reportedSessionIds: unordered_set_i32,
    pub m_injectedScripts: unordered_map_i32_shared_ptr_InjectedScript,
    pub m_weakCallbackData: *mut InspectedContext_WeakCallbackData,
    pub m_internalObjects: Global_EphemeronTable,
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
