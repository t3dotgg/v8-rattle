// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/bindings.cc

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{
    None_, Object, Object_Wrappable, Object_WrapperTypeInfo, kEmbedderDataTypeTagDefault, side_effect_type,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Name, String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, weak_callback_type};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_iterator_5fba};
use crate::lib::__utility::pair::pair_6126;
use crate::lib::map::{__Cr_op_eq_T_T_414b9, __map_iterator, map_c042};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_d5ee;
use crate::src::base::logging::V8_Fatal;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::benchmark_utils::{BenchmarkWithIsolate, kEmbedderId, kInstanceOffset, kTypeOffset};
use crate::test_::benchmarks::cpp::copies::include::cppgc::allocation::{
    MakeGarbageCollected_ManagedGlobalWrappable, MakeGarbageCollected_ManagedWrappableValue,
};
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::{
    make_unique_06cc, make_unique_54c8, make_unique_931a, make_unique_99f2,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, State_StateIterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::DoNotOptimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

pub const kPerContextDataTag: u16 = 1;

pub unsafe fn v8_str(x: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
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
    pub unsafe fn dtor(this: *mut Self) { map_c042::__Cr_dtor_6bd81(&raw mut (*this).object_templates); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBase {
    pub base: Object_Wrappable,
    pub wrapper_: TracedReference<Value>,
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
                GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
            },
            GetHumanReadableName: ManagedWrappableBase::GetHumanReadableName,
            GetWrapperTypeInfo: |p0| unsafe { Object_Wrappable::GetWrapperTypeInfo(p0 as *const Object_Wrappable) },
            Trace: ManagedWrappableBase::Trace,
        },
    },));

impl ManagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Object_Wrappable::new(), wrapper_: TracedReference::<Value>::new() };
        this.base.base.vptr = &raw const ManagedWrappableBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Object_Wrappable::dtor(this as *mut Object_Wrappable); }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, value: Local<Value>) {
        TracedReference::<Value>::v8_Reset_Isolate_ptr_T_358_bf12d(
            &raw mut (*this).wrapper_,
            isolate,
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn GetHumanReadableName(this: *const Self) -> *const i8 { c"ManagedWrappableBase".as_ptr() }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_172::<Value>(visitor, &raw const (*this).wrapper_);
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
                GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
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
                GarbageCollected::<Object_Wrappable>::op_delete(p0 as *mut rt::c_void);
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
    pub wrapper_: Global<Value>,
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
            wrapper_: Global::<Value>::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const UnmanagedWrappableBase_VTABLE.0.0.slots as *const rt::Table;
        Global::<Value>::dtor(&raw mut (*this).wrapper_);
    }

    #[inline]
    pub unsafe fn SetWrapper(this: *mut Self, isolate: *mut Isolate, value: Local<Value>) {
        PersistentBase::<Value>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).wrapper_.base,
            isolate,
            &raw const value,
        );
        PersistentBase::<Value>::SetWeak_T::<Self>(
            &raw mut (*this).wrapper_.base,
            this,
            Some(Self::FirstWeakCallback),
            weak_callback_type::kParameter,
        );
    }

    #[inline]
    pub unsafe fn FirstWeakCallback(data: *const WeakCallbackInfo<Self>) {
        let wrappable = <WeakCallbackInfo<Self>>::GetParameter(data);
        PersistentBase::<Value>::Reset(&raw mut (*wrappable).wrapper_.base);
        <WeakCallbackInfo<Self>>::SetSecondPassCallback(data, Some(Self::SecondWeakCallback));
    }

    #[inline]
    pub unsafe fn SecondWeakCallback(data: *const WeakCallbackInfo<Self>) {
        let wrappable = <WeakCallbackInfo<Self>>::GetParameter(data);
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
) -> Local<ObjectTemplate> {
    let it =
        map_c042::__Cr_find_T_395df(&raw mut (*data).object_templates, &ManagedWrappableValue_wrapper_type_info.p());
    let instance_tpl: Local<ObjectTemplate> = if __Cr_op_eq_T_T_414b9::<
        *mut WrapperTypeInfo,
        Global<ObjectTemplate>,
        __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    >(
        it,
        map_c042::end::<__Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>(&raw mut (*data).object_templates),
    ) {
        let function_template = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function_template));
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            number_of_internal_fields,
        );
        map_c042::emplace_02f1(
            &raw mut (*data).object_templates,
            &mut ManagedWrappableValue_wrapper_type_info.p(),
            &mut rt::scoped(Global::<ObjectTemplate>::new_Isolate_ptr_T_367(isolate, object_template)).0,
        );
        object_template
    } else {
        PersistentBase::<ObjectTemplate>::Get(
            &raw mut (*__map_iterator::<__tree_iterator_5fba>::__Cr_op_arrow_const_f7497(&raw const it)).second
                as *const PersistentBase<ObjectTemplate>,
            isolate,
        )
    };
    instance_tpl
}

pub unsafe fn GetInstanceTemplateForContext_UnmanagedWrappableValue(
    isolate: *mut Isolate,
    data: *mut PerContextData,
    wrapper_type_info: *mut WrapperTypeInfo,
    number_of_internal_fields: i32,
) -> Local<ObjectTemplate> {
    let it =
        map_c042::__Cr_find_T_395df(&raw mut (*data).object_templates, &UnmanagedWrappableValue_wrapper_type_info.p());
    let instance_tpl: Local<ObjectTemplate> = if __Cr_op_eq_T_T_414b9::<
        *mut WrapperTypeInfo,
        Global<ObjectTemplate>,
        __Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>,
    >(
        it,
        map_c042::end::<__Cr___tree_node_c55ed<__value_type_d5ee, pair_6126>>(&raw mut (*data).object_templates),
    ) {
        let function_template = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const function_template));
        ObjectTemplate::SetInternalFieldCount(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template),
            number_of_internal_fields,
        );
        map_c042::emplace_02f1(
            &raw mut (*data).object_templates,
            &mut UnmanagedWrappableValue_wrapper_type_info.p(),
            &mut rt::scoped(Global::<ObjectTemplate>::new_Isolate_ptr_T_367(isolate, object_template)).0,
        );
        object_template
    } else {
        PersistentBase::<ObjectTemplate>::Get(
            &raw mut (*__map_iterator::<__tree_iterator_5fba>::__Cr_op_arrow_const_f7497(&raw const it)).second
                as *const PersistentBase<ObjectTemplate>,
            isolate,
        )
    };
    instance_tpl
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase<ConcreteBindings> {
    pub base: BenchmarkWithIsolate,
    pub context_: Global<Context>,
    pub _of: std::marker::PhantomData<ConcreteBindings>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase_vtable<ConcreteBindings> {
    pub destroy: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>),
    pub delete: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>),
    pub Run: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub SetUp: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *const State),
    pub TearDown: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *const State),
    pub SetUp_2: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub TearDown_2: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub _of: std::marker::PhantomData<ConcreteBindings>,
}

pub static BindingsBenchmarkBase_ManagedBindings_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBase_vtable<ManagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBase_vtable::<ManagedBindings> {
        destroy: BindingsBenchmarkBase::<ManagedBindings>::local_dtor_059af,
        delete: |p0| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::local_dtor_059af(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: BindingsBenchmarkBase::<ManagedBindings>::local_SetUp_State_ref_4dd96,
        TearDown_2: BindingsBenchmarkBase::<ManagedBindings>::local_TearDown_State_ref_070d7,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl BindingsBenchmarkBase<ManagedBindings> {
    #[inline]
    pub unsafe fn local_ctor_63361(this: *mut Self) {
        BenchmarkWithIsolate::ctor(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn local_dtor_059af(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).context_);
        BenchmarkWithIsolate::dtor(this as *mut BenchmarkWithIsolate);
    }

    #[inline]
    pub unsafe fn local_AccessorReturningWrapper_FunctionCallbackInfo_Value_ref_5ec25(
        info: *const FunctionCallbackInfo<Value>,
    ) {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let mut ctx = Isolate::GetCurrentContext(isolate);
        let data = Context::GetAlignedPointerFromEmbedderData(
            Local::<Context>::op_arrow(&raw const ctx),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        // Unwrap: Get the C++ instance pointer.
        let receiver = ManagedBindings::Unwrap_ManagedGlobalWrappable(
            isolate,
            FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info),
        );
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
        ReturnValue::<Value>::SetNonEmpty::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            v8_wrapper,
        );
    }

    #[inline]
    pub unsafe fn local_AccessorReturningSmi_FunctionCallbackInfo_Value_ref_c0194(
        info: *const FunctionCallbackInfo<Value>,
    ) {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        // Unwrap: Get the C++ instance pointer.
        let receiver = ManagedBindings::Unwrap_ManagedGlobalWrappable(
            isolate,
            FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info),
        );
        // Invoke the actual operation.
        let return_value = ManagedGlobalWrappable::GetSmiNumber(receiver);
        // Return Smi.
        ReturnValue::<Value>::Set_u16(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            return_value,
        );
    }

    #[inline]
    pub unsafe fn local_SetUp_State_ref_4dd96(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let object_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const proxy_template_function));
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::local_AccessorReturningWrapper_FunctionCallbackInfo_Value_ref_5ec25),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::local_AccessorReturningSmi_FunctionCallbackInfo_Value_ref_c0194),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        map_c042::ctor(&raw mut (*per_context_data).object_templates);
        Context::SetAlignedPointerInEmbedderDataV2(
            Local::<Context>::op_arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            kPerContextDataTag,
        );
        let global_wrappable = ManagedBindings::CreateGlobalWrappable(per_context_data);
        rt::check!(
            Object::IsApiWrapper(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                &raw const context
            )))),
            V8_Fatal,
            c"context->Global()->IsApiWrapper()"
        );
        ManagedBindings::AssociateWithWrapper(
            isolate,
            Context::Global(Local::<Context>::op_arrow(&raw const context)),
            ManagedGlobalWrappable_wrapper_type_info.p(),
            global_wrappable as *mut ManagedWrappableBase,
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            isolate,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
    }

    #[inline]
    pub unsafe fn local_TearDown_State_ref_070d7(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::Get(&raw const (*this).context_.base, isolate);
        let p_1 = Context::GetAlignedPointerFromEmbedderData(
            Local::<Context>::op_arrow(&raw const context),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        if !p_1.is_null() {
            PerContextData::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        Context::Exit(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
    }
}

pub static BindingsBenchmarkBase_UnmanagedBindings_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBase_vtable<UnmanagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBase_vtable::<UnmanagedBindings> {
        destroy: BindingsBenchmarkBase::<UnmanagedBindings>::local_dtor_db2b9,
        delete: |p0| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::local_dtor_db2b9(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: BindingsBenchmarkBase::<UnmanagedBindings>::local_SetUp_State_ref_4e6d5,
        TearDown_2: BindingsBenchmarkBase::<UnmanagedBindings>::local_TearDown_State_ref_ad0b2,
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl BindingsBenchmarkBase<UnmanagedBindings> {
    #[inline]
    pub unsafe fn local_ctor_021c1(this: *mut Self) {
        BenchmarkWithIsolate::ctor(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn local_dtor_db2b9(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const BindingsBenchmarkBase_UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
        Global::<Context>::dtor(&raw mut (*this).context_);
        BenchmarkWithIsolate::dtor(this as *mut BenchmarkWithIsolate);
    }

    #[inline]
    pub unsafe fn local_AccessorReturningWrapper_FunctionCallbackInfo_Value_ref_f8f85(
        info: *const FunctionCallbackInfo<Value>,
    ) {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let mut ctx = Isolate::GetCurrentContext(isolate);
        let data = Context::GetAlignedPointerFromEmbedderData(
            Local::<Context>::op_arrow(&raw const ctx),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        // Unwrap: Get the C++ instance pointer.
        let receiver = UnmanagedBindings::Unwrap_UnmanagedGlobalWrappable(
            isolate,
            FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info),
        );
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
        ReturnValue::<Value>::SetNonEmpty::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            v8_wrapper,
        );
    }

    #[inline]
    pub unsafe fn local_AccessorReturningSmi_FunctionCallbackInfo_Value_ref_049d8(
        info: *const FunctionCallbackInfo<Value>,
    ) {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        // Unwrap: Get the C++ instance pointer.
        let receiver = UnmanagedBindings::Unwrap_UnmanagedGlobalWrappable(
            isolate,
            FunctionCallbackInfo::<Value>::This::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
            >(info),
        );
        // Invoke the actual operation.
        let return_value = UnmanagedGlobalWrappable::GetSmiNumber(receiver);
        // Return Smi.
        ReturnValue::<Value>::Set_u16(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            return_value,
        );
    }

    #[inline]
    pub unsafe fn local_SetUp_State_ref_4e6d5(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let mut object_template =
            FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const proxy_template_function));
        UnmanagedBindings::SetupContextTemplate(&raw mut object_template);
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::local_AccessorReturningWrapper_FunctionCallbackInfo_Value_ref_f8f85),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            None_,
        );
        Template::SetAccessorProperty(
            Local::<ObjectTemplate>::op_arrow(&raw const object_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::New(
                isolate,
                Some(Self::local_AccessorReturningSmi_FunctionCallbackInfo_Value_ref_049d8),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        map_c042::ctor(&raw mut (*per_context_data).object_templates);
        Context::SetAlignedPointerInEmbedderDataV2(
            Local::<Context>::op_arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            kPerContextDataTag,
        );
        let global_wrappable = UnmanagedBindings::CreateGlobalWrappable(per_context_data);
        rt::check!(
            Object::IsApiWrapper(Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                &raw const context
            )))),
            V8_Fatal,
            c"context->Global()->IsApiWrapper()"
        );
        UnmanagedBindings::AssociateWithWrapper(
            isolate,
            Context::Global(Local::<Context>::op_arrow(&raw const context)),
            UnmanagedGlobalWrappable_wrapper_type_info.p(),
            global_wrappable as *mut UnmanagedWrappableBase,
        );
        PersistentBase::<Context>::v8_Reset_Isolate_ptr_T_465_379b9(
            &raw mut (*this).context_.base,
            isolate,
            &raw const context,
        );
        Context::Enter(Local::<Context>::op_arrow(&raw const context));
    }

    #[inline]
    pub unsafe fn local_TearDown_State_ref_ad0b2(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::Get(&raw const (*this).context_.base, isolate);
        let p_1 = Context::GetAlignedPointerFromEmbedderData(
            Local::<Context>::op_arrow(&raw const context),
            kEmbedderId as i32,
            kPerContextDataTag,
        ) as *mut PerContextData;
        if !p_1.is_null() {
            PerContextData::dtor(p_1);
            rt::operator_delete(p_1 as *mut rt::c_void);
        }
        Context::Exit(Local::<Context>::op_arrow(&raw const context));
        PersistentBase::<Context>::Reset(&raw mut (*this).context_.base);
    }
}

impl<ConcreteBindings: Copy> BindingsBenchmarkBase<ConcreteBindings> {
    #[inline]
    pub unsafe fn CompileBenchmarkScript(this: *mut Self, source: *const i8) -> Local<Script> {
        rt::local!(handle_scope, EscapableHandleScope);
        EscapableHandleScope::ctor(handle_scope, BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate));
        let _handle_scope = rt::guard(handle_scope);
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::Escape::<Script>(handle_scope, script)
    }

    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::Get(
            &raw const (*this).context_.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings {
    pub base: BindingsBenchmarkBase<UnmanagedBindings>,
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
                BindingsBenchmarkBase::<UnmanagedBindings>::local_SetUp_State_ref_4e6d5(
                    p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                    p1,
                )
            },
            TearDown_2: |p0, p1| unsafe {
                BindingsBenchmarkBase::<UnmanagedBindings>::local_TearDown_State_ref_ad0b2(
                    p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                    p1,
                )
            },
            BenchmarkCase: |p0, p1| rt::pure_virtual(),
        },
    },));

impl UnmanagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::local_ctor_021c1(this as *mut BindingsBenchmarkBase<Self>);
        *(this as *mut *const rt::Table) = &raw const UnmanagedBindings_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::local_dtor_db2b9(this as *mut BindingsBenchmarkBase<Self>);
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
        context: *mut Local<Context>,
        data: *mut PerContextData,
        wrappable: *mut UnmanagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = GetInstanceTemplateForContext_UnmanagedWrappableValue(
            isolate,
            data,
            UnmanagedWrappableValue_wrapper_type_info.p(),
            2,
        );
        let v8_wrapper = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::AssociateWithWrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn AssociateWithWrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local<Object>,
        info: *mut WrapperTypeInfo,
        wrappable: *mut UnmanagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::SetAlignedPointerInInternalField(
            Local::<Object>::op_arrow(&raw const v8_wrapper),
            kTypeOffset as i32,
            info as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        Object::SetAlignedPointerInInternalField(
            Local::<Object>::op_arrow(&raw const v8_wrapper),
            kInstanceOffset as i32,
            wrappable as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        // Set C++ to V8 reference.
        UnmanagedWrappableBase::SetWrapper(wrappable, isolate, Local::<Value>::new_T_373::<Object>(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn Unwrap_UnmanagedGlobalWrappable(
        isolate: *mut Isolate,
        thiz: Local<Object>,
    ) -> *mut UnmanagedGlobalWrappable {
        Object::GetAlignedPointerFromInternalField(
            Local::<Object>::op_arrow(&raw const thiz),
            kInstanceOffset as i32,
            kEmbedderDataTypeTagDefault,
        ) as *mut UnmanagedGlobalWrappable
    }

    #[inline]
    pub unsafe fn SetupContextTemplate(object_template: *mut Local<ObjectTemplate>) {
        ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(object_template), 2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings {
    pub base: BindingsBenchmarkBase<ManagedBindings>,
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
            BindingsBenchmarkBase::<ManagedBindings>::local_SetUp_State_ref_4dd96(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::local_TearDown_State_ref_070d7(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl ManagedBindings {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::local_ctor_63361(this as *mut BindingsBenchmarkBase<Self>);
        *(this as *mut *const rt::Table) = &raw const ManagedBindings_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::local_dtor_059af(this as *mut BindingsBenchmarkBase<Self>);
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
        context: *mut Local<Context>,
        data: *mut PerContextData,
        wrappable: *mut ManagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = GetInstanceTemplateForContext_ManagedWrappableValue(
            isolate,
            data,
            ManagedWrappableValue_wrapper_type_info.p(),
            0,
        );
        let v8_wrapper = MaybeLocal::<Object>::ToLocalChecked(&mut ObjectTemplate::NewInstance(
            Local::<ObjectTemplate>::op_arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::AssociateWithWrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn AssociateWithWrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local<Object>,
        info: *mut WrapperTypeInfo,
        wrappable: *mut ManagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::Wrap_Local_Object_ref::<28416>(isolate, &raw const v8_wrapper, wrappable as *mut Object_Wrappable);
        // Set C++ to V8 reference.
        ManagedWrappableBase::SetWrapper(wrappable, isolate, Local::<Value>::new_T_373::<Object>(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn Unwrap_ManagedGlobalWrappable(
        isolate: *mut Isolate,
        thiz: Local<Object>,
    ) -> *mut ManagedGlobalWrappable {
        Object::Unwrap::<ManagedGlobalWrappable, 28416>(isolate, &raw const thiz)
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
            BindingsBenchmarkBase::<UnmanagedBindings>::local_SetUp_State_ref_4e6d5(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::local_TearDown_State_ref_ad0b2(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        BenchmarkCase: UnmanagedBindings_AccessorReturningWrapper_Benchmark::BenchmarkCase,
    },
},));

impl UnmanagedBindings_AccessorReturningWrapper_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = BindingsBenchmarkBase::<UnmanagedBindings>::v8_context(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
        );
        let script = BindingsBenchmarkBase::<UnmanagedBindings>::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
            *kScriptInvocingAccessorReturingWrapper.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnmanagedBindings::ctor(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const UnmanagedBindings_AccessorReturningWrapper_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"UnmanagedBindings/AccessorReturningWrapper".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedBindings::dtor(this as *mut UnmanagedBindings); }
}

pub static benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark() {
    *benchmark_uniq_2UnmanagedBindings_AccessorReturningWrapper_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            UnmanagedBindings_AccessorReturningWrapper_Benchmark,
        >(&mut rt::scoped(make_unique_54c8()).0))
    };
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
            BindingsBenchmarkBase::<ManagedBindings>::local_SetUp_State_ref_4dd96(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::local_TearDown_State_ref_070d7(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        BenchmarkCase: ManagedBindings_AccessorReturningWrapper_Benchmark::BenchmarkCase,
    },
},));

impl ManagedBindings_AccessorReturningWrapper_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase::<ManagedBindings>::v8_context(this as *mut BindingsBenchmarkBase<ManagedBindings>);
        let script = BindingsBenchmarkBase::<ManagedBindings>::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase<ManagedBindings>,
            *kScriptInvocingAccessorReturingWrapper.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ManagedBindings::ctor(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const ManagedBindings_AccessorReturningWrapper_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"ManagedBindings/AccessorReturningWrapper".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedBindings::dtor(this as *mut ManagedBindings); }
}

pub static benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark() {
    *benchmark_uniq_3ManagedBindings_AccessorReturningWrapper_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            ManagedBindings_AccessorReturningWrapper_Benchmark,
        >(&mut rt::scoped(make_unique_06cc()).0))
    };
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
            BindingsBenchmarkBase::<UnmanagedBindings>::local_SetUp_State_ref_4e6d5(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::local_TearDown_State_ref_ad0b2(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        BenchmarkCase: UnmanagedBindings_AccessorReturningSmi_Benchmark::BenchmarkCase,
    },
},));

impl UnmanagedBindings_AccessorReturningSmi_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = BindingsBenchmarkBase::<UnmanagedBindings>::v8_context(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
        );
        let script = BindingsBenchmarkBase::<UnmanagedBindings>::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
            *kScriptInvocingAccessorReturingSmi.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnmanagedBindings::ctor(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const UnmanagedBindings_AccessorReturningSmi_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"UnmanagedBindings/AccessorReturningSmi".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnmanagedBindings::dtor(this as *mut UnmanagedBindings); }
}

pub static benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark() {
    *benchmark_uniq_4UnmanagedBindings_AccessorReturningSmi_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            UnmanagedBindings_AccessorReturningSmi_Benchmark,
        >(&mut rt::scoped(make_unique_99f2()).0))
    };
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
            BindingsBenchmarkBase::<ManagedBindings>::local_SetUp_State_ref_4dd96(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        TearDown_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::local_TearDown_State_ref_070d7(
                p0 as *mut BindingsBenchmarkBase<ManagedBindings>,
                p1,
            )
        },
        BenchmarkCase: ManagedBindings_AccessorReturningSmi_Benchmark::BenchmarkCase,
    },
},));

impl ManagedBindings_AccessorReturningSmi_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase::<ManagedBindings>::v8_context(this as *mut BindingsBenchmarkBase<ManagedBindings>);
        let script = BindingsBenchmarkBase::<ManagedBindings>::CompileBenchmarkScript(
            this as *mut BindingsBenchmarkBase<ManagedBindings>,
            *kScriptInvocingAccessorReturingSmi.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            let mut result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            DoNotOptimize::<Local<Value>>(&raw mut result);
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ManagedBindings::ctor(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) =
            &raw const ManagedBindings_AccessorReturningSmi_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"ManagedBindings/AccessorReturningSmi".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ManagedBindings::dtor(this as *mut ManagedBindings); }
}

pub static benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark() {
    *benchmark_uniq_5ManagedBindings_AccessorReturningSmi_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<
            ManagedBindings_AccessorReturningSmi_Benchmark,
        >(&mut rt::scoped(make_unique_931a()).0))
    };
}
