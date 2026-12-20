// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/bindings.cc

use crate::include::cppgc::garbage_collected::GarbageCollected_Wrappable;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    EscapableHandleScope, HandleScope, Local_Context, Local_Data, Local_FunctionTemplate, Local_Name, Local_Object,
    Local_ObjectTemplate, Local_Signature, Local_String_, Local_Value, MaybeLocal_Object, MaybeLocal_ObjectTemplate,
    MaybeLocal_String_, MaybeLocal_Value, v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{
    None_, Object, Object_Wrappable, Object_WrapperTypeInfo, kEmbedderDataTypeTagDefault, side_effect_type,
};
use crate::include::v8_persistent_handle::{
    Global_Context, Global_ObjectTemplate, Global_Value, PersistentBase_Context, PersistentBase_ObjectTemplate,
    PersistentBase_Value,
};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Template, constructor_behavior};
use crate::include::v8_traced_handle::TracedReference_Value;
use crate::include::v8_weak_callback_info::weak_callback_type;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::benchmark_utils::{BenchmarkWithIsolate, kEmbedderId, kInstanceOffset, kTypeOffset};
use crate::test_::benchmarks::cpp::copies::include::cppgc::allocation::{
    MakeGarbageCollected_ManagedGlobalWrappable, MakeGarbageCollected_ManagedWrappableValue,
};
use crate::test_::benchmarks::cpp::copies::include::v8_weak_callback_info::WeakCallbackInfo_UnmanagedWrappableBase;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{
    make_unique_0b76, make_unique_6254, make_unique_b820, make_unique_e656, unique_ptr_Benchmark,
};
use crate::test_::benchmarks::cpp::copies::lib::map::{__map_iterator_d88b, map_c042, op_eq___map_iterator_d88b_ref};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{
    State, State_StateIterator, State_StateIterator_Value,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::DoNotOptimize_Local_Value;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

pub const kPerContextDataTag: u16 = 1;

pub unsafe fn v8_str(x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        Isolate::GetCurrent(),
        x,
        new_string_type::kNormal,
        -1,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperTypeInfo {
    pub base: Object_WrapperTypeInfo,
    pub embedder_id: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerContextData {
    pub allocation_handle: *mut AllocationHandle,
    pub object_templates: map_c042,
}

impl PerContextData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_c042::dtor(&raw mut (*this).object_templates); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBase {
    pub base: Object_Wrappable,
    pub wrapper_: TracedReference_Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBase_vtable {
    pub destroy: unsafe fn(*mut ManagedWrappableBase),
    pub delete: unsafe fn(*mut ManagedWrappableBase),
    pub GetHumanReadableName: unsafe fn(*const ManagedWrappableBase) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const ManagedWrappableBase) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const ManagedWrappableBase, *mut Visitor),
}

pub static ManagedWrappableBase_VTABLE: rt::Const<(rt::VTable<ManagedWrappableBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedWrappableBase_vtable {
            destroy: ManagedWrappableBase::dtor,
            delete: |p0| unsafe {
                ManagedWrappableBase::dtor(p0);
                GarbageCollected_Wrappable::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: ManagedWrappableBase::GetHumanReadableName,
            GetWrapperTypeInfo: |p0| unsafe { Object_Wrappable::GetWrapperTypeInfo(p0 as *const Object_Wrappable) },
            Trace: ManagedWrappableBase::Trace,
        },
    },));

impl ManagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Object_Wrappable::new(), wrapper_: TracedReference_Value::new() };
        this.base.base.vptr = &raw const ManagedWrappableBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Object_Wrappable::dtor(this as *mut Object_Wrappable); }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, value: Local_Value) {
        TracedReference_Value::Reset_Value(&raw mut (*this).wrapper_, isolate, &raw const value);
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"ManagedWrappableBase".as_ptr() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_TracedReference_Value(visitor, &raw const (*this).wrapper_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableValue {
    pub base: ManagedWrappableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableValue_vtable {
    pub destroy: unsafe fn(*mut ManagedWrappableValue),
    pub delete: unsafe fn(*mut ManagedWrappableValue),
    pub GetHumanReadableName: unsafe fn(*const ManagedWrappableValue) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const ManagedWrappableValue) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const ManagedWrappableValue, *mut Visitor),
}

pub static ManagedWrappableValue_VTABLE: rt::Const<(rt::VTable<ManagedWrappableValue_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedWrappableValue_vtable {
            destroy: ManagedWrappableValue::dtor,
            delete: |p0| unsafe {
                ManagedWrappableValue::dtor(p0);
                GarbageCollected_Wrappable::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: |p0| unsafe {
                ManagedWrappableBase::GetHumanReadableName(p0 as *const ManagedWrappableBase)
            },
            GetWrapperTypeInfo: ManagedWrappableValue::GetWrapperTypeInfo,
            Trace: |p0, p1| unsafe { ManagedWrappableBase::Trace(p0 as *const ManagedWrappableBase, p1) },
        },
    },));

impl ManagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ManagedWrappableValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedWrappableBase::dtor(this as *mut ManagedWrappableBase); }

    #[inline]
    pub unsafe fn GetWrapperTypeInfo(this: *const Self) -> *const Object_WrapperTypeInfo {
        ManagedWrappableValue_wrapper_type_info.p() as *const Object_WrapperTypeInfo
    }
}

pub static ManagedWrappableValue_wrapper_type_info: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedGlobalWrappable {
    pub base: ManagedWrappableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedGlobalWrappable_vtable {
    pub destroy: unsafe fn(*mut ManagedGlobalWrappable),
    pub delete: unsafe fn(*mut ManagedGlobalWrappable),
    pub GetHumanReadableName: unsafe fn(*const ManagedGlobalWrappable) -> *const i8,
    pub GetWrapperTypeInfo: unsafe fn(*const ManagedGlobalWrappable) -> *const WrapperTypeInfo,
    pub Trace: unsafe fn(*const ManagedGlobalWrappable, *mut Visitor),
}

pub static ManagedGlobalWrappable_VTABLE: rt::Const<(rt::VTable<ManagedGlobalWrappable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedGlobalWrappable_vtable {
            destroy: ManagedGlobalWrappable::dtor,
            delete: |p0| unsafe {
                ManagedGlobalWrappable::dtor(p0);
                GarbageCollected_Wrappable::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: |p0| unsafe {
                ManagedWrappableBase::GetHumanReadableName(p0 as *const ManagedWrappableBase)
            },
            GetWrapperTypeInfo: ManagedGlobalWrappable::GetWrapperTypeInfo,
            Trace: |p0, p1| unsafe { ManagedWrappableBase::Trace(p0 as *const ManagedWrappableBase, p1) },
        },
    },));

impl ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const ManagedGlobalWrappable_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedWrappableBase::dtor(this as *mut ManagedWrappableBase); }

    #[inline]
    pub unsafe fn GetWrapperTypeInfo(this: *const Self) -> *const WrapperTypeInfo {
        ManagedGlobalWrappable_wrapper_type_info.p()
    }

    #[inline]
    pub unsafe fn GetWrappableValue(
        this: *mut Self,
        allocation_Handle: *mut AllocationHandle,
    ) -> *mut ManagedWrappableValue {
        MakeGarbageCollected_ManagedWrappableValue(allocation_Handle)
    }

    #[inline]
    pub unsafe fn GetSmiNumber(this: *mut Self) -> u16 { 17 }
}

pub static ManagedGlobalWrappable_wrapper_type_info: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableBase_vtable {
    pub destroy: unsafe fn(*mut UnmanagedWrappableBase),
    pub delete: unsafe fn(*mut UnmanagedWrappableBase),
    pub GetWrapperTypeInfo: unsafe fn(*mut UnmanagedWrappableBase) -> *mut WrapperTypeInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableBase {
    pub vptr: *const rt::Table,
    pub wrapper_: Global_Value,
}

pub static UnmanagedWrappableBase_VTABLE: rt::Const<(rt::VTable<UnmanagedWrappableBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedWrappableBase_vtable {
            destroy: UnmanagedWrappableBase::dtor,
            delete: |p0| unsafe {
                UnmanagedWrappableBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetWrapperTypeInfo: |p0| rt::pure_virtual(),
        },
    },));

impl UnmanagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const UnmanagedWrappableBase_VTABLE.0.0.slots as *const rt::Table,
            wrapper_: Global_Value::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UnmanagedWrappableBase_VTABLE.0.0.slots as *const rt::Table;
        Global_Value::dtor(&raw mut (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, value: Local_Value) {
        PersistentBase_Value::Reset_Value(&raw mut (*this).wrapper_.base, isolate, &raw const value);
        PersistentBase_Value::SetWeak_UnmanagedWrappableBase(
            &raw mut (*this).wrapper_.base,
            this,
            Some(Self::FirstWeakCallback),
            weak_callback_type::kParameter,
        );
    }

    #[inline]
    pub unsafe fn FirstWeakCallback(data: *const WeakCallbackInfo_UnmanagedWrappableBase) {
        let wrappable = WeakCallbackInfo_UnmanagedWrappableBase::GetParameter(data);
        PersistentBase_Value::Reset(&raw mut (*wrappable).wrapper_.base);
        WeakCallbackInfo_UnmanagedWrappableBase::SetSecondPassCallback(data, Some(Self::SecondWeakCallback));
    }

    #[inline]
    pub unsafe fn SecondWeakCallback(data: *const WeakCallbackInfo_UnmanagedWrappableBase) {
        let wrappable = WeakCallbackInfo_UnmanagedWrappableBase::GetParameter(data);
        if !wrappable.is_null() {
            ((**(wrappable as *const *const UnmanagedWrappableBase_vtable)).delete)(wrappable);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableValue {
    pub base: UnmanagedWrappableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableValue_vtable {
    pub destroy: unsafe fn(*mut UnmanagedWrappableValue),
    pub delete: unsafe fn(*mut UnmanagedWrappableValue),
    pub GetWrapperTypeInfo: unsafe fn(*mut UnmanagedWrappableValue) -> *mut WrapperTypeInfo,
}

pub static UnmanagedWrappableValue_VTABLE: rt::Const<(rt::VTable<UnmanagedWrappableValue_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedWrappableValue_vtable {
            destroy: UnmanagedWrappableValue::dtor,
            delete: |p0| unsafe {
                UnmanagedWrappableValue::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetWrapperTypeInfo: UnmanagedWrappableValue::GetWrapperTypeInfo,
        },
    },));

impl UnmanagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.base.vptr = &raw const UnmanagedWrappableValue_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedWrappableBase::dtor(this as *mut UnmanagedWrappableBase); }

    #[inline]
    pub unsafe fn GetWrapperTypeInfo(this: *mut Self) -> *mut WrapperTypeInfo {
        UnmanagedWrappableValue_wrapper_type_info.p()
    }
}

pub static UnmanagedWrappableValue_wrapper_type_info: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedGlobalWrappable {
    pub base: UnmanagedWrappableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedGlobalWrappable_vtable {
    pub destroy: unsafe fn(*mut UnmanagedGlobalWrappable),
    pub delete: unsafe fn(*mut UnmanagedGlobalWrappable),
    pub GetWrapperTypeInfo: unsafe fn(*mut UnmanagedGlobalWrappable) -> *mut WrapperTypeInfo,
}

pub static UnmanagedGlobalWrappable_VTABLE: rt::Const<(rt::VTable<UnmanagedGlobalWrappable_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedGlobalWrappable_vtable {
            destroy: UnmanagedGlobalWrappable::dtor,
            delete: |p0| unsafe {
                UnmanagedGlobalWrappable::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetWrapperTypeInfo: UnmanagedGlobalWrappable::GetWrapperTypeInfo,
        },
    },));

impl UnmanagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.base.vptr = &raw const UnmanagedGlobalWrappable_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedWrappableBase::dtor(this as *mut UnmanagedWrappableBase); }

    #[inline]
    pub unsafe fn GetWrapperTypeInfo(this: *mut Self) -> *mut WrapperTypeInfo {
        UnmanagedGlobalWrappable_wrapper_type_info.p()
    }

    #[inline]
    pub unsafe fn GetWrappableValue(this: *mut Self) -> *mut UnmanagedWrappableValue {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedWrappableValue>()) as *mut UnmanagedWrappableValue,
            UnmanagedWrappableValue::new(),
        )
    }

    #[inline]
    pub unsafe fn GetSmiNumber(this: *mut Self) -> u16 { 17 }
}

pub static UnmanagedGlobalWrappable_wrapper_type_info: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

pub unsafe fn GetInstanceTemplateForContext_ManagedWrappableValue(
    isolate: *mut Isolate,
    data: *mut PerContextData,
    wrapper_type_info: *mut WrapperTypeInfo,
    number_of_internal_fields: i32,
) -> Local_ObjectTemplate {
    let it = map_c042::find(&raw mut (*data).object_templates, &ManagedWrappableValue_wrapper_type_info.p());
    let mut instance_tpl = Local_ObjectTemplate::new();
    if op_eq___map_iterator_d88b_ref(it, map_c042::end(&raw mut (*data).object_templates)) {
        let function_template = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const function_template));
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&raw const object_template),
            number_of_internal_fields,
        );
        map_c042::emplace_02f1(
            &raw mut (*data).object_templates,
            &mut ManagedWrappableValue_wrapper_type_info.p(),
            &mut rt::scoped(Global_ObjectTemplate::new_ObjectTemplate(isolate, object_template)).0,
        );
        instance_tpl = object_template;
    } else {
        instance_tpl = PersistentBase_ObjectTemplate::Get(
            &raw const (*__map_iterator_d88b::op_arrow(&raw const it)).second.base,
            isolate,
        );
    }
    instance_tpl
}

pub unsafe fn GetInstanceTemplateForContext_UnmanagedWrappableValue(
    isolate: *mut Isolate,
    data: *mut PerContextData,
    wrapper_type_info: *mut WrapperTypeInfo,
    number_of_internal_fields: i32,
) -> Local_ObjectTemplate {
    let it = map_c042::find(&raw mut (*data).object_templates, &UnmanagedWrappableValue_wrapper_type_info.p());
    let mut instance_tpl = Local_ObjectTemplate::new();
    if op_eq___map_iterator_d88b_ref(it, map_c042::end(&raw mut (*data).object_templates)) {
        let function_template = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const function_template));
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&raw const object_template),
            number_of_internal_fields,
        );
        map_c042::emplace_02f1(
            &raw mut (*data).object_templates,
            &mut UnmanagedWrappableValue_wrapper_type_info.p(),
            &mut rt::scoped(Global_ObjectTemplate::new_ObjectTemplate(isolate, object_template)).0,
        );
        instance_tpl = object_template;
    } else {
        instance_tpl = PersistentBase_ObjectTemplate::Get(
            &raw const (*__map_iterator_d88b::op_arrow(&raw const it)).second.base,
            isolate,
        );
    }
    instance_tpl
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase_ManagedBindings {
    pub base: BenchmarkWithIsolate,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase_ManagedBindings_vtable {
    pub destroy: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings),
    pub delete: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings),
    pub Run: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *mut State),
    pub SetUp: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *const State),
    pub TearDown: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *const State),
    pub SetUp_2: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *mut State),
    pub TearDown_2: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BindingsBenchmarkBase_ManagedBindings, *mut State),
}

pub static BindingsBenchmarkBase_ManagedBindings_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBase_ManagedBindings_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBase_ManagedBindings_vtable {
        destroy: BindingsBenchmarkBase_ManagedBindings::dtor,
        delete: |p0| unsafe {
            BindingsBenchmarkBase_ManagedBindings::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: BindingsBenchmarkBase_ManagedBindings::SetUp,
        TearDown_2: BindingsBenchmarkBase_ManagedBindings::TearDown,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithIsolate::ctor(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
        Global_Context::dtor(&raw mut (*this).context_);
        BenchmarkWithIsolate::dtor(this as *mut BenchmarkWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase_UnmanagedBindings {
    pub base: BenchmarkWithIsolate,
    pub context_: Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase_UnmanagedBindings_vtable {
    pub destroy: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings),
    pub delete: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings),
    pub Run: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *mut State),
    pub SetUp: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *const State),
    pub TearDown: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *const State),
    pub SetUp_2: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *mut State),
    pub TearDown_2: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BindingsBenchmarkBase_UnmanagedBindings, *mut State),
}

pub static BindingsBenchmarkBase_UnmanagedBindings_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBase_UnmanagedBindings_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBase_UnmanagedBindings_vtable {
        destroy: BindingsBenchmarkBase_UnmanagedBindings::dtor,
        delete: |p0| unsafe {
            BindingsBenchmarkBase_UnmanagedBindings::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: BindingsBenchmarkBase_UnmanagedBindings::SetUp,
        TearDown_2: BindingsBenchmarkBase_UnmanagedBindings::TearDown,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithIsolate::ctor(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global_Context::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
        Global_Context::dtor(&raw mut (*this).context_);
        BenchmarkWithIsolate::dtor(this as *mut BenchmarkWithIsolate);
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn AccessorReturningWrapper(info: *const FunctionCallbackInfo_Value) {
        // Preamble.
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut ctx = Isolate::GetCurrentContext(isolate);
        let data = Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const ctx),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        // Unwrap: Get the C++ instance pointer.
        let receiver = ManagedBindings::Unwrap_ManagedGlobalWrappable(isolate, FunctionCallbackInfo_Value::This(info));
        // Invoke the actual operation.
        let return_value = ManagedBindings::GetWrappableValue(data, receiver);
        // Wrap the C++ value with a JS value.
        let v8_wrapper = ManagedBindings::Wrap(
            isolate,
            &raw mut ctx,
            data,
            return_value as *mut ManagedWrappableBase,
            ManagedWrappableValue_wrapper_type_info.p(),
        );
        // Return the JS value back to V8.
        ReturnValue_Value::SetNonEmpty_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), v8_wrapper);
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn AccessorReturningWrapper(info: *const FunctionCallbackInfo_Value) {
        // Preamble.
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let mut ctx = Isolate::GetCurrentContext(isolate);
        let data = Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const ctx),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        // Unwrap: Get the C++ instance pointer.
        let receiver =
            UnmanagedBindings::Unwrap_UnmanagedGlobalWrappable(isolate, FunctionCallbackInfo_Value::This(info));
        // Invoke the actual operation.
        let return_value = UnmanagedBindings::GetWrappableValue(data, receiver);
        // Wrap the C++ value with a JS value.
        let v8_wrapper = UnmanagedBindings::Wrap(
            isolate,
            &raw mut ctx,
            data,
            return_value as *mut UnmanagedWrappableBase,
            UnmanagedWrappableValue_wrapper_type_info.p(),
        );
        // Return the JS value back to V8.
        ReturnValue_Value::SetNonEmpty_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), v8_wrapper);
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn AccessorReturningSmi(info: *const FunctionCallbackInfo_Value) {
        // Preamble.
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        // Unwrap: Get the C++ instance pointer.
        let receiver = ManagedBindings::Unwrap_ManagedGlobalWrappable(isolate, FunctionCallbackInfo_Value::This(info));
        // Invoke the actual operation.
        let return_value = ManagedGlobalWrappable::GetSmiNumber(receiver);
        // Return Smi.
        ReturnValue_Value::Set_u16(&mut FunctionCallbackInfo_Value::GetReturnValue(info), return_value);
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn AccessorReturningSmi(info: *const FunctionCallbackInfo_Value) {
        // Preamble.
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        // Unwrap: Get the C++ instance pointer.
        let receiver =
            UnmanagedBindings::Unwrap_UnmanagedGlobalWrappable(isolate, FunctionCallbackInfo_Value::This(info));
        // Invoke the actual operation.
        let return_value = UnmanagedGlobalWrappable::GetSmiNumber(receiver);
        // Return Smi.
        ReturnValue_Value::Set_u16(&mut FunctionCallbackInfo_Value::GetReturnValue(info), return_value);
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const proxy_template_function));
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::AccessorReturningWrapper),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::AccessorReturningSmi),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data: *mut PerContextData =
            rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        map_c042::ctor(&raw mut (*per_context_data).object_templates);
        Context::SetAlignedPointerInEmbedderDataV2(
            Local_Context::op_arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            kPerContextDataTag,
        );
        let global_wrappable = ManagedBindings::CreateGlobalWrappable(per_context_data);
        rt::check!(
            Object::IsApiWrapper(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context)))),
            V8_Fatal,
            c"context->Global()->IsApiWrapper()"
        );
        ManagedBindings::AssociateWithWrapper(
            isolate,
            Context::Global(Local_Context::op_arrow(&raw const context)),
            ManagedGlobalWrappable_wrapper_type_info.p(),
            global_wrappable as *mut ManagedWrappableBase,
        );
        PersistentBase_Context::Reset_Context(&raw mut (*this).context_.base, isolate, &raw const context);
        Context::Enter(Local_Context::op_arrow(&raw const context));
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let mut object_template =
            FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const proxy_template_function));
        UnmanagedBindings::SetupContextTemplate(&raw mut object_template);
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::AccessorReturningWrapper),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&raw const object_template) as *mut Template,
            Local_Name::new_String_(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::AccessorReturningSmi),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local_FunctionTemplate::new(),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new_ObjectTemplate(object_template),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data: *mut PerContextData =
            rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        map_c042::ctor(&raw mut (*per_context_data).object_templates);
        Context::SetAlignedPointerInEmbedderDataV2(
            Local_Context::op_arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            kPerContextDataTag,
        );
        let global_wrappable = UnmanagedBindings::CreateGlobalWrappable(per_context_data);
        rt::check!(
            Object::IsApiWrapper(Local_Object::op_arrow(&Context::Global(Local_Context::op_arrow(&raw const context)))),
            V8_Fatal,
            c"context->Global()->IsApiWrapper()"
        );
        UnmanagedBindings::AssociateWithWrapper(
            isolate,
            Context::Global(Local_Context::op_arrow(&raw const context)),
            UnmanagedGlobalWrappable_wrapper_type_info.p(),
            global_wrappable as *mut UnmanagedWrappableBase,
        );
        PersistentBase_Context::Reset_Context(&raw mut (*this).context_.base, isolate, &raw const context);
        Context::Enter(Local_Context::op_arrow(&raw const context));
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, isolate);
        let p_1 = Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        if !p_1.is_null() {
            PerContextData::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        Context::Exit(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn TearDown(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase_Context::Get(&raw const (*this).context_.base, isolate);
        let p_1 = Context::GetAlignedPointerFromEmbedderData(
            Local_Context::op_arrow(&raw const context),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        if !p_1.is_null() {
            PerContextData::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        Context::Exit(Local_Context::op_arrow(&raw const context));
        PersistentBase_Context::Reset(&raw mut (*this).context_.base);
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn CompileBenchmarkScript(this: *mut Self, source: *const i8) -> v8_Local_Script_c65f6 {
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(
            &raw mut handle_scope,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        );
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::Escape_Script(&raw mut handle_scope, script)
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn CompileBenchmarkScript(this: *mut Self, source: *const i8) -> v8_Local_Script_c65f6 {
        let mut handle_scope = rt::room!(EscapableHandleScope);
        EscapableHandleScope::ctor(
            &raw mut handle_scope,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        );
        let _handle_scope = rt::guard(&raw mut handle_scope);
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::Escape_Script(&raw mut handle_scope, script)
    }
}

impl BindingsBenchmarkBase_ManagedBindings {
    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

impl BindingsBenchmarkBase_UnmanagedBindings {
    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local_Context {
        PersistentBase_Context::Get(
            &raw const (*this).context_.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings {
    pub base: BindingsBenchmarkBase_UnmanagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings_vtable {
    pub destroy: unsafe fn(*mut UnmanagedBindings),
    pub delete: unsafe fn(*mut UnmanagedBindings),
    pub Run: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub SetUp: unsafe fn(*mut UnmanagedBindings, *const State),
    pub TearDown: unsafe fn(*mut UnmanagedBindings, *const State),
    pub SetUp_2: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub TearDown_2: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub BenchmarkCase: unsafe fn(*mut UnmanagedBindings, *mut State),
}

pub static UnmanagedBindings_VTABLE: rt::Const<(rt::VTable<UnmanagedBindings_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedBindings_vtable {
            destroy: UnmanagedBindings::dtor,
            delete: |p0| unsafe {
                UnmanagedBindings::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe {
                BindingsBenchmarkBase_UnmanagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_UnmanagedBindings, p1)
            },
            TearDown_2: |p0, p1| unsafe {
                BindingsBenchmarkBase_UnmanagedBindings::TearDown(
                    p0 as *mut BindingsBenchmarkBase_UnmanagedBindings,
                    p1,
                )
            },
            BenchmarkCase: |p0, p1| rt::pure_virtual(),
        },
    },));

impl UnmanagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BindingsBenchmarkBase_UnmanagedBindings::ctor(this as *mut BindingsBenchmarkBase_UnmanagedBindings);
        *(this as *mut *const rt::Table) = &raw const UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BindingsBenchmarkBase_UnmanagedBindings::dtor(this as *mut BindingsBenchmarkBase_UnmanagedBindings);
    }

    #[inline(always)]
    pub unsafe fn GetWrappableValue(
        data: *mut PerContextData,
        receiver: *mut UnmanagedGlobalWrappable,
    ) -> *mut UnmanagedWrappableValue {
        UnmanagedGlobalWrappable::GetWrappableValue(receiver)
    }

    #[inline(always)]
    pub unsafe fn CreateGlobalWrappable(p1: *mut PerContextData) -> *mut UnmanagedGlobalWrappable {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedGlobalWrappable>()) as *mut UnmanagedGlobalWrappable,
            UnmanagedGlobalWrappable::new(),
        )
    }

    #[inline(always)]
    pub unsafe fn Wrap(
        isolate: *mut Isolate,
        context: *mut Local_Context,
        data: *mut PerContextData,
        wrappable: *mut UnmanagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local_Object {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = GetInstanceTemplateForContext_UnmanagedWrappableValue(
            isolate,
            data,
            UnmanagedWrappableValue_wrapper_type_info.p(),
            2,
        );
        let v8_wrapper = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::AssociateWithWrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn AssociateWithWrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local_Object,
        info: *mut WrapperTypeInfo,
        wrappable: *mut UnmanagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const v8_wrapper),
            kTypeOffset as i32,
            info as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const v8_wrapper),
            kInstanceOffset as i32,
            wrappable as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        // Set C++ to V8 reference.
        UnmanagedWrappableBase::SetWrapper(wrappable, isolate, Local_Value::new_Object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn Unwrap_UnmanagedGlobalWrappable(
        isolate: *mut Isolate,
        thiz: Local_Object,
    ) -> *mut UnmanagedGlobalWrappable {
        Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&raw const thiz),
            kInstanceOffset as i32,
            kEmbedderDataTypeTagDefault,
        ) as *mut UnmanagedGlobalWrappable
    }

    #[inline]
    pub unsafe fn SetupContextTemplate(object_template: *mut Local_ObjectTemplate) {
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(object_template), 2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings {
    pub base: BindingsBenchmarkBase_ManagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings_vtable {
    pub destroy: unsafe fn(*mut ManagedBindings),
    pub delete: unsafe fn(*mut ManagedBindings),
    pub Run: unsafe fn(*mut ManagedBindings, *mut State),
    pub SetUp: unsafe fn(*mut ManagedBindings, *const State),
    pub TearDown: unsafe fn(*mut ManagedBindings, *const State),
    pub SetUp_2: unsafe fn(*mut ManagedBindings, *mut State),
    pub TearDown_2: unsafe fn(*mut ManagedBindings, *mut State),
    pub BenchmarkCase: unsafe fn(*mut ManagedBindings, *mut State),
}

pub static ManagedBindings_VTABLE: rt::Const<(rt::VTable<ManagedBindings_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindings_vtable {
        destroy: ManagedBindings::dtor,
        delete: |p0| unsafe {
            ManagedBindings::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::TearDown(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl ManagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BindingsBenchmarkBase_ManagedBindings::ctor(this as *mut BindingsBenchmarkBase_ManagedBindings);
        *(this as *mut *const rt::Table) = &raw const ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BindingsBenchmarkBase_ManagedBindings::dtor(this as *mut BindingsBenchmarkBase_ManagedBindings);
    }

    #[inline(always)]
    pub unsafe fn GetWrappableValue(
        data: *mut PerContextData,
        receiver: *mut ManagedGlobalWrappable,
    ) -> *mut ManagedWrappableValue {
        ManagedGlobalWrappable::GetWrappableValue(receiver, (*data).allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn CreateGlobalWrappable(per_context_data: *mut PerContextData) -> *mut ManagedGlobalWrappable {
        MakeGarbageCollected_ManagedGlobalWrappable((*per_context_data).allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn Wrap(
        isolate: *mut Isolate,
        context: *mut Local_Context,
        data: *mut PerContextData,
        wrappable: *mut ManagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local_Object {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = GetInstanceTemplateForContext_ManagedWrappableValue(
            isolate,
            data,
            ManagedWrappableValue_wrapper_type_info.p(),
            0,
        );
        let v8_wrapper = MaybeLocal_Object::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local_ObjectTemplate::op_arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::AssociateWithWrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn AssociateWithWrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local_Object,
        info: *mut WrapperTypeInfo,
        wrappable: *mut ManagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::Wrap_28416(isolate, &raw const v8_wrapper, wrappable as *mut Object_Wrappable);
        // Set C++ to V8 reference.
        ManagedWrappableBase::SetWrapper(wrappable, isolate, Local_Value::new_Object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn Unwrap_ManagedGlobalWrappable(
        isolate: *mut Isolate,
        thiz: Local_Object,
    ) -> *mut ManagedGlobalWrappable {
        Object::Unwrap_28416_ManagedGlobalWrappable(isolate, &raw const thiz)
    }
}

pub static kScriptInvocingAccessorReturingWrapper: rt::Global<*const i8> = rt::Global::new(
    c"function invoke() { globalThis.accessorReturningWrapper; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings_AccessorReturningWrapper_Benchmark {
    pub base: UnmanagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable {
    pub destroy: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark),
    pub delete: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark),
    pub Run: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut UnmanagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
}

pub static UnmanagedBindings_AccessorReturningWrapper_Benchmark_VTABLE: rt::Const<(
    rt::VTable<UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnmanagedBindings_AccessorReturningWrapper_Benchmark_vtable {
        destroy: UnmanagedBindings_AccessorReturningWrapper_Benchmark::dtor,
        delete: |p0| unsafe {
            UnmanagedBindings_AccessorReturningWrapper_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_UnmanagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_UnmanagedBindings, p1)
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_UnmanagedBindings::TearDown(p0 as *mut BindingsBenchmarkBase_UnmanagedBindings, p1)
        },
        BenchmarkCase: UnmanagedBindings_AccessorReturningWrapper_Benchmark::BenchmarkCase,
    },
},));

impl UnmanagedBindings_AccessorReturningWrapper_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase_UnmanagedBindings::v8_context(this as *mut BindingsBenchmarkBase_UnmanagedBindings);
        let script = BindingsBenchmarkBase_UnmanagedBindings::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase_UnmanagedBindings,
            *kScriptInvocingAccessorReturingWrapper.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize_Local_Value(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnmanagedBindings::ctor(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const UnmanagedBindings_AccessorReturningWrapper_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"UnmanagedBindings/AccessorReturningWrapper".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedBindings::dtor(this as *mut UnmanagedBindings); }
}

pub static benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark() {
    *benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark.start() =
        { RegisterBenchmarkInternal(unique_ptr_Benchmark::new_b8d2(&mut rt::scoped(make_unique_b820()).0)) };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings_AccessorReturningWrapper_Benchmark {
    pub base: ManagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings_AccessorReturningWrapper_Benchmark_vtable {
    pub destroy: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark),
    pub delete: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark),
    pub Run: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut ManagedBindings_AccessorReturningWrapper_Benchmark, *mut State),
}

pub static ManagedBindings_AccessorReturningWrapper_Benchmark_VTABLE: rt::Const<(
    rt::VTable<ManagedBindings_AccessorReturningWrapper_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindings_AccessorReturningWrapper_Benchmark_vtable {
        destroy: ManagedBindings_AccessorReturningWrapper_Benchmark::dtor,
        delete: |p0| unsafe {
            ManagedBindings_AccessorReturningWrapper_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::TearDown(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        BenchmarkCase: ManagedBindings_AccessorReturningWrapper_Benchmark::BenchmarkCase,
    },
},));

impl ManagedBindings_AccessorReturningWrapper_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase_ManagedBindings::v8_context(this as *mut BindingsBenchmarkBase_ManagedBindings);
        let script = BindingsBenchmarkBase_ManagedBindings::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase_ManagedBindings,
            *kScriptInvocingAccessorReturingWrapper.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize_Local_Value(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ManagedBindings::ctor(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const ManagedBindings_AccessorReturningWrapper_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"ManagedBindings/AccessorReturningWrapper".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedBindings::dtor(this as *mut ManagedBindings); }
}

pub static benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark() {
    *benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark.start() =
        { RegisterBenchmarkInternal(unique_ptr_Benchmark::new_f659(&mut rt::scoped(make_unique_0b76()).0)) };
}

pub static kScriptInvocingAccessorReturingSmi: rt::Global<*const i8> = rt::Global::new(
    c"function invoke() { globalThis.accessorReturningSmi; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings_AccessorReturningSmi_Benchmark {
    pub base: UnmanagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable {
    pub destroy: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark),
    pub delete: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark),
    pub Run: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut UnmanagedBindings_AccessorReturningSmi_Benchmark, *mut State),
}

pub static UnmanagedBindings_AccessorReturningSmi_Benchmark_VTABLE: rt::Const<(
    rt::VTable<UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnmanagedBindings_AccessorReturningSmi_Benchmark_vtable {
        destroy: UnmanagedBindings_AccessorReturningSmi_Benchmark::dtor,
        delete: |p0| unsafe {
            UnmanagedBindings_AccessorReturningSmi_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_UnmanagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_UnmanagedBindings, p1)
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_UnmanagedBindings::TearDown(p0 as *mut BindingsBenchmarkBase_UnmanagedBindings, p1)
        },
        BenchmarkCase: UnmanagedBindings_AccessorReturningSmi_Benchmark::BenchmarkCase,
    },
},));

impl UnmanagedBindings_AccessorReturningSmi_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase_UnmanagedBindings::v8_context(this as *mut BindingsBenchmarkBase_UnmanagedBindings);
        let script = BindingsBenchmarkBase_UnmanagedBindings::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase_UnmanagedBindings,
            *kScriptInvocingAccessorReturingSmi.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize_Local_Value(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnmanagedBindings::ctor(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const UnmanagedBindings_AccessorReturningSmi_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"UnmanagedBindings/AccessorReturningSmi".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedBindings::dtor(this as *mut UnmanagedBindings); }
}

pub static benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark() {
    *benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark.start() =
        { RegisterBenchmarkInternal(unique_ptr_Benchmark::new_91ef(&mut rt::scoped(make_unique_e656()).0)) };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings_AccessorReturningSmi_Benchmark {
    pub base: ManagedBindings,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings_AccessorReturningSmi_Benchmark_vtable {
    pub destroy: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark),
    pub delete: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark),
    pub Run: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut ManagedBindings_AccessorReturningSmi_Benchmark, *mut State),
}

pub static ManagedBindings_AccessorReturningSmi_Benchmark_VTABLE: rt::Const<(
    rt::VTable<ManagedBindings_AccessorReturningSmi_Benchmark_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindings_AccessorReturningSmi_Benchmark_vtable {
        destroy: ManagedBindings_AccessorReturningSmi_Benchmark::dtor,
        delete: |p0| unsafe {
            ManagedBindings_AccessorReturningSmi_Benchmark::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::SetUp(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase_ManagedBindings::TearDown(p0 as *mut BindingsBenchmarkBase_ManagedBindings, p1)
        },
        BenchmarkCase: ManagedBindings_AccessorReturningSmi_Benchmark::BenchmarkCase,
    },
},));

impl ManagedBindings_AccessorReturningSmi_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase_ManagedBindings::v8_context(this as *mut BindingsBenchmarkBase_ManagedBindings);
        let script = BindingsBenchmarkBase_ManagedBindings::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase_ManagedBindings,
            *kScriptInvocingAccessorReturingSmi.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let unused_: State_StateIterator_Value = begin_1.op_deref();
            let mut result = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize_Local_Value(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ManagedBindings::ctor(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const ManagedBindings_AccessorReturningSmi_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"ManagedBindings/AccessorReturningSmi".as_ptr(), rt::zeroed!(allocator_i8));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedBindings::dtor(this as *mut ManagedBindings); }
}

pub static benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark() {
    *benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark.start() =
        { RegisterBenchmarkInternal(unique_ptr_Benchmark::new_b80c(&mut rt::scoped(make_unique_6254()).0)) };
}
