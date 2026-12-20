// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/bindings.cc

use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, New, make_garbage_collected};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_cppgc::TraceTraitTracedReference;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{
    EMBEDDER_DATA_TYPE_TAG_DEFAULT, NONE, Object, ObjectWrappable, ObjectWrapperTypeInfo, SideEffectType,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_primitive::{Name, NewStringType, String};
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::map::{MapObjectTemplate, __map_iterator, eq};
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::{TreeIteratorObjectTemplate, TreeNodeObjectTemplate};
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::check;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::benchmark_utils::{BenchmarkWithIsolate, EMBEDDER_ID, INSTANCE_OFFSET, TYPE_OFFSET};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;

pub const PER_CONTEXT_DATA_TAG: u16 = 1;

pub unsafe fn v8_str(x: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        x,
        NewStringType::Normal,
        -1,
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperTypeInfo {
    pub base: ObjectWrapperTypeInfo,
    pub embedder_id: u16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerContextData {
    pub allocation_handle: *mut AllocationHandle,
    pub object_templates: MapObjectTemplate,
}

impl PerContextData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapObjectTemplate::destroy::<TreeNodeObjectTemplate, ()>(&raw mut (*this).object_templates);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBase {
    pub base: ObjectWrappable,
    pub wrapper: TracedReference<Value>,
}

impl ManagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ObjectWrappable::new(), wrapper: TracedReference::<Value>::new() };
        this.base.base.vptr = rt::table!(MANAGED_WRAPPABLE_BASE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectWrappable::destroy(this as *mut ObjectWrappable); }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, isolate: *mut Isolate, value: Local<Value>) {
        TracedReference::<Value>::reset(&raw mut (*this).wrapper, isolate, &raw const value);
    }

    #[inline]
    pub unsafe fn get_human_readable_name(this: *const Self) -> *const i8 { c"ManagedWrappableBase".as_ptr() }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Value>, TraceTraitTracedReference<TracedReference<Value>>>(
            visitor,
            &raw const (*this).wrapper,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBaseVtable {
    pub destroy: unsafe fn(*mut ManagedWrappableBase),
    pub delete: unsafe fn(*mut ManagedWrappableBase),
    pub get_human_readable_name: unsafe fn(*const ManagedWrappableBase) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const ManagedWrappableBase) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const ManagedWrappableBase, *mut Visitor),
}

pub static MANAGED_WRAPPABLE_BASE_VTABLE: rt::Const<(rt::VTable<ManagedWrappableBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedWrappableBaseVtable {
            destroy: ManagedWrappableBase::destroy,
            delete: |p0| unsafe {
                ManagedWrappableBase::destroy(p0);
                GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: ManagedWrappableBase::get_human_readable_name,
            get_wrapper_type_info: |p0| unsafe { ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable) },
            trace: ManagedWrappableBase::trace,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableValue {
    pub base: ManagedWrappableBase,
}

impl ManagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(MANAGED_WRAPPABLE_VALUE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) {
        ((**(this as *const *const ManagedWrappableValueVtable)).destroy)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ManagedWrappableBase::destroy(this as *mut ManagedWrappableBase); }
}

rt::forward!(ManagedWrappableValue as New: new() -> Self = Self::new);
rt::forward!(ManagedWrappableValue as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

impl ManagedWrappableValue {
    #[inline]
    pub unsafe fn get_wrapper_type_info(this: *const Self) -> *const ObjectWrapperTypeInfo {
        WRAPPER_TYPE_INFO.p() as *const ObjectWrapperTypeInfo
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableValueVtable {
    pub destroy: unsafe fn(*mut ManagedWrappableValue),
    pub delete: unsafe fn(*mut ManagedWrappableValue),
    pub get_human_readable_name: unsafe fn(*const ManagedWrappableValue) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const ManagedWrappableValue) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const ManagedWrappableValue, *mut Visitor),
}

pub static MANAGED_WRAPPABLE_VALUE_VTABLE: rt::Const<(rt::VTable<ManagedWrappableValueVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedWrappableValueVtable {
            destroy: ManagedWrappableValue::destroy,
            delete: |p0| unsafe {
                ManagedWrappableValue::destroy(p0);
                GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: |p0| unsafe {
                ManagedWrappableBase::get_human_readable_name(p0 as *const ManagedWrappableBase)
            },
            get_wrapper_type_info: ManagedWrappableValue::get_wrapper_type_info,
            trace: |p0, p1| unsafe { ManagedWrappableBase::trace(p0 as *const ManagedWrappableBase, p1) },
        },
    },));

pub static WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

rt::forward!(ManagedWrappableValue as WrapperTypeInfo_2: value() -> &'static rt::Global<WrapperTypeInfo> = &WRAPPER_TYPE_INFO);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedGlobalWrappable {
    pub base: ManagedWrappableBase,
}

impl ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(MANAGED_GLOBAL_WRAPPABLE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) {
        ((**(this as *const *const ManagedGlobalWrappableVtable)).destroy)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ManagedWrappableBase::destroy(this as *mut ManagedWrappableBase); }
}

rt::forward!(ManagedGlobalWrappable as New: new() -> Self = Self::new);
rt::forward!(ManagedGlobalWrappable as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

impl ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn get_wrapper_type_info(this: *const Self) -> *const WrapperTypeInfo {
        MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p()
    }

    #[inline]
    pub unsafe fn get_wrappable_value(
        this: *mut Self,
        allocation_handle: *mut AllocationHandle,
    ) -> *mut ManagedWrappableValue {
        make_garbage_collected::<
            ManagedWrappableValue,
            AllocationDispatcher<ManagedWrappableValue, { CanContainMixins::No as i32 }>,
            0,
        >(allocation_handle)
    }

    #[inline]
    pub unsafe fn get_smi_number(this: *mut Self) -> u16 { 17 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedGlobalWrappableVtable {
    pub destroy: unsafe fn(*mut ManagedGlobalWrappable),
    pub delete: unsafe fn(*mut ManagedGlobalWrappable),
    pub get_human_readable_name: unsafe fn(*const ManagedGlobalWrappable) -> *const i8,
    pub get_wrapper_type_info: unsafe fn(*const ManagedGlobalWrappable) -> *const WrapperTypeInfo,
    pub trace: unsafe fn(*const ManagedGlobalWrappable, *mut Visitor),
}

pub static MANAGED_GLOBAL_WRAPPABLE_VTABLE: rt::Const<(rt::VTable<ManagedGlobalWrappableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ManagedGlobalWrappableVtable {
            destroy: ManagedGlobalWrappable::destroy,
            delete: |p0| unsafe {
                ManagedGlobalWrappable::destroy(p0);
                GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
            },
            get_human_readable_name: |p0| unsafe {
                ManagedWrappableBase::get_human_readable_name(p0 as *const ManagedWrappableBase)
            },
            get_wrapper_type_info: ManagedGlobalWrappable::get_wrapper_type_info,
            trace: |p0, p1| unsafe { ManagedWrappableBase::trace(p0 as *const ManagedWrappableBase, p1) },
        },
    },));

rt::forward!(ManagedGlobalWrappable as GetSmiNumber: get_smi_number(this: *mut Self) -> u16 = Self::get_smi_number);

pub static MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableBase {
    pub vptr: *const rt::Table,
    pub wrapper: Global<Value>,
}

impl UnmanagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: rt::table!(UNMANAGED_WRAPPABLE_BASE_VTABLE), wrapper: Global::<Value>::new() }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UnmanagedWrappableBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(UNMANAGED_WRAPPABLE_BASE_VTABLE);
        Global::<Value>::destroy(&raw mut (*this).wrapper);
    }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, isolate: *mut Isolate, value: Local<Value>) {
        PersistentBase::<Value>::reset_with_isolate(&raw mut (*this).wrapper.base, isolate, &raw const value);
        PersistentBase::<Value>::set_weak_with_parameter::<Self>(
            &raw mut (*this).wrapper.base,
            this,
            Some(Self::first_weak_callback),
            WeakCallbackType::Parameter,
        );
    }

    #[inline]
    pub unsafe fn first_weak_callback(data: *const WeakCallbackInfo<Self>) {
        let wrappable = <WeakCallbackInfo<Self>>::get_parameter(data);
        PersistentBase::<Value>::reset(&raw mut (*wrappable).wrapper.base);
        <WeakCallbackInfo<Self>>::set_second_pass_callback(data, Some(Self::second_weak_callback));
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: *const WeakCallbackInfo<Self>) {
        let wrappable = <WeakCallbackInfo<Self>>::get_parameter(data);
        if !wrappable.is_null() {
            Self::delete(wrappable);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableBaseVtable {
    pub destroy: unsafe fn(*mut UnmanagedWrappableBase),
    pub delete: unsafe fn(*mut UnmanagedWrappableBase),
    pub get_wrapper_type_info: unsafe fn(*mut UnmanagedWrappableBase) -> *mut WrapperTypeInfo,
}

pub static UNMANAGED_WRAPPABLE_BASE_VTABLE: rt::Const<(rt::VTable<UnmanagedWrappableBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedWrappableBaseVtable {
            destroy: UnmanagedWrappableBase::destroy,
            delete: |p0| unsafe {
                UnmanagedWrappableBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_wrapper_type_info: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableValue {
    pub base: UnmanagedWrappableBase,
}

impl UnmanagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.base.vptr = rt::table!(UNMANAGED_WRAPPABLE_VALUE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnmanagedWrappableBase::destroy(this as *mut UnmanagedWrappableBase); }

    #[inline]
    pub unsafe fn get_wrapper_type_info(this: *mut Self) -> *mut WrapperTypeInfo {
        UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableValueVtable {
    pub destroy: unsafe fn(*mut UnmanagedWrappableValue),
    pub delete: unsafe fn(*mut UnmanagedWrappableValue),
    pub get_wrapper_type_info: unsafe fn(*mut UnmanagedWrappableValue) -> *mut WrapperTypeInfo,
}

pub static UNMANAGED_WRAPPABLE_VALUE_VTABLE: rt::Const<(rt::VTable<UnmanagedWrappableValueVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedWrappableValueVtable {
            destroy: UnmanagedWrappableValue::destroy,
            delete: |p0| unsafe {
                UnmanagedWrappableValue::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_wrapper_type_info: UnmanagedWrappableValue::get_wrapper_type_info,
        },
    },));

pub static UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

rt::forward!(UnmanagedWrappableValue as WrapperTypeInfo_2: value() -> &'static rt::Global<WrapperTypeInfo> = &UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedGlobalWrappable {
    pub base: UnmanagedWrappableBase,
}

impl UnmanagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.base.vptr = rt::table!(UNMANAGED_GLOBAL_WRAPPABLE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnmanagedWrappableBase::destroy(this as *mut UnmanagedWrappableBase); }

    #[inline]
    pub unsafe fn get_wrapper_type_info(this: *mut Self) -> *mut WrapperTypeInfo {
        UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p()
    }

    #[inline]
    pub unsafe fn get_wrappable_value(this: *mut Self) -> *mut UnmanagedWrappableValue {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedWrappableValue>()) as *mut UnmanagedWrappableValue,
            UnmanagedWrappableValue::new(),
        )
    }

    #[inline]
    pub unsafe fn get_smi_number(this: *mut Self) -> u16 { 17 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedGlobalWrappableVtable {
    pub destroy: unsafe fn(*mut UnmanagedGlobalWrappable),
    pub delete: unsafe fn(*mut UnmanagedGlobalWrappable),
    pub get_wrapper_type_info: unsafe fn(*mut UnmanagedGlobalWrappable) -> *mut WrapperTypeInfo,
}

pub static UNMANAGED_GLOBAL_WRAPPABLE_VTABLE: rt::Const<(rt::VTable<UnmanagedGlobalWrappableVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedGlobalWrappableVtable {
            destroy: UnmanagedGlobalWrappable::destroy,
            delete: |p0| unsafe {
                UnmanagedGlobalWrappable::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_wrapper_type_info: UnmanagedGlobalWrappable::get_wrapper_type_info,
        },
    },));

rt::forward!(UnmanagedGlobalWrappable as GetSmiNumber: get_smi_number(this: *mut Self) -> u16 = Self::get_smi_number);

pub static UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

pub trait WrapperTypeInfo_2: Sized {
    unsafe fn value() -> &'static rt::Global<WrapperTypeInfo>;
}

pub unsafe fn get_instance_template_for_context<WrappableValueType: Copy>(
    isolate: *mut Isolate,
    data: *mut PerContextData,
    wrapper_type_info: *mut WrapperTypeInfo,
    number_of_internal_fields: i32,
) -> Local<ObjectTemplate>
where
    WrappableValueType: WrapperTypeInfo_2,
{
    let it = MapObjectTemplate::find_mut_2(
        &raw mut (*data).object_templates,
        &<WrappableValueType as WrapperTypeInfo_2>::value().p(),
    );
    let instance_tpl: Local<ObjectTemplate> =
        if eq::<*mut WrapperTypeInfo, Global<ObjectTemplate>, TreeNodeObjectTemplate>(
            it,
            MapObjectTemplate::end_mut(&raw mut (*data).object_templates),
        ) {
            let function_template = FunctionTemplate::make(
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
            let object_template =
                FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const function_template));
            ObjectTemplate::set_internal_field_count(
                Local::<ObjectTemplate>::arrow(&raw const object_template),
                number_of_internal_fields,
            );
            MapObjectTemplate::emplace::<
                *mut *mut WrapperTypeInfo,
                *mut Global<ObjectTemplate>,
                TreeNodeObjectTemplate,
                *mut WrapperTypeInfo,
                Global<ObjectTemplate>,
                (),
            >(
                &raw mut (*data).object_templates,
                &mut <WrappableValueType as WrapperTypeInfo_2>::value().p(),
                &mut rt::scoped(Global::<ObjectTemplate>::with_isolate(isolate, object_template)).0,
            );
            object_template
        } else {
            PersistentBase::<ObjectTemplate>::get(
                &raw mut (*__map_iterator::<TreeIteratorObjectTemplate>::arrow(&raw const it)).second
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
    pub context: Global<Context>,
    pub _of: std::marker::PhantomData<ConcreteBindings>,
}

impl BindingsBenchmarkBase<ManagedBindings> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithIsolate::construct(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE);
        (*this).context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE);
        Global::<Context>::destroy(&raw mut (*this).context);
        BenchmarkWithIsolate::destroy(this as *mut BenchmarkWithIsolate);
    }

    pub unsafe fn accessor_returning_wrapper_by_pointer(info: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_wrapper::<ManagedGlobalWrappable, ManagedWrappableValue, ManagedWrappableBase>(info)
    }

    pub unsafe fn accessor_returning_smi_by_pointer(info: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_smi::<ManagedGlobalWrappable>(info)
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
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
        let object_template =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const proxy_template_function));
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_wrapper_by_pointer),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_smi_by_pointer),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        MapObjectTemplate::construct(&raw mut (*per_context_data).object_templates);
        Context::set_aligned_pointer_in_embedder_data_v2_void(
            Local::<Context>::arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            PER_CONTEXT_DATA_TAG,
        );
        let global_wrappable = ManagedBindings::create_global_wrappable(per_context_data);
        check!(
            Object::is_api_wrapper(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(
                &raw const context
            )))),
            c"context->Global()->IsApiWrapper()"
        );
        ManagedBindings::associate_with_wrapper(
            isolate,
            Context::global(Local::<Context>::arrow(&raw const context)),
            MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p(),
            global_wrappable as *mut ManagedWrappableBase,
        );
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, isolate, &raw const context);
        Context::enter(Local::<Context>::arrow(&raw const context));
    }

    pub unsafe fn tear_down_by_pointer(this: *mut Self, state: *mut State) { Self::tear_down(this, state) }
}

impl BindingsBenchmarkBase<UnmanagedBindings> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithIsolate::construct(this as *mut BenchmarkWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE);
        (*this).context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE);
        Global::<Context>::destroy(&raw mut (*this).context);
        BenchmarkWithIsolate::destroy(this as *mut BenchmarkWithIsolate);
    }

    pub unsafe fn accessor_returning_wrapper_by_pointer(info: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_wrapper::<UnmanagedGlobalWrappable, UnmanagedWrappableValue, UnmanagedWrappableBase>(
            info,
        )
    }

    pub unsafe fn accessor_returning_smi_by_pointer(info: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_smi::<UnmanagedGlobalWrappable>(info)
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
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
        let mut object_template =
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const proxy_template_function));
        UnmanagedBindings::setup_context_template(&raw mut object_template);
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(v8_str(c"accessorReturningWrapper".as_ptr())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_wrapper_by_pointer),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&raw const object_template) as *mut Template,
            Local::<Name>::from_local(v8_str(c"accessorReturningSmi".as_ptr())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_smi_by_pointer),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            ),
            Local::<FunctionTemplate>::new(),
            NONE,
        );
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(object_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()) as *mut PerContextData;
        (*per_context_data).allocation_handle =
            BenchmarkWithIsolate::allocation_handle(this as *mut BenchmarkWithIsolate);
        MapObjectTemplate::construct(&raw mut (*per_context_data).object_templates);
        Context::set_aligned_pointer_in_embedder_data_v2_void(
            Local::<Context>::arrow(&raw const context),
            0,
            per_context_data as *mut rt::c_void,
            PER_CONTEXT_DATA_TAG,
        );
        let global_wrappable = UnmanagedBindings::create_global_wrappable(per_context_data);
        check!(
            Object::is_api_wrapper(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(
                &raw const context
            )))),
            c"context->Global()->IsApiWrapper()"
        );
        UnmanagedBindings::associate_with_wrapper(
            isolate,
            Context::global(Local::<Context>::arrow(&raw const context)),
            UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p(),
            global_wrappable as *mut UnmanagedWrappableBase,
        );
        PersistentBase::<Context>::reset_with_isolate(&raw mut (*this).context.base, isolate, &raw const context);
        Context::enter(Local::<Context>::arrow(&raw const context));
    }

    pub unsafe fn tear_down_by_pointer(this: *mut Self, state: *mut State) { Self::tear_down(this, state) }
}

impl<ConcreteBindings: Copy> BindingsBenchmarkBase<ConcreteBindings> {
    #[inline]
    pub unsafe fn accessor_returning_wrapper<T: Copy, U: Copy, V: Copy>(info: *const FunctionCallbackInfo<Value>)
    where
        ConcreteBindings: Unwrap<T> + GetWrappableValue<T, U> + Wrap<V>,
        U: WrapperTypeInfo_2,
    {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let mut ctx = Isolate::get_current_context(isolate);
        let data = Context::get_aligned_pointer_from_embedder_data(
            Local::<Context>::arrow(&raw const ctx),
            EMBEDDER_ID as i32,
            PER_CONTEXT_DATA_TAG,
        ) as *mut PerContextData;
        // Unwrap: Get the C++ instance pointer.
        let receiver = <ConcreteBindings as Unwrap<T>>::unwrap(isolate, FunctionCallbackInfo::<Value>::this_(info));
        // Invoke the actual operation.
        let return_value = <ConcreteBindings as GetWrappableValue<T, U>>::get_wrappable_value(data, receiver);
        // Wrap the C++ value with a JS value.
        let v8_wrapper = <ConcreteBindings as Wrap<V>>::wrap(
            isolate,
            &raw mut ctx,
            data,
            return_value as *mut V,
            <U as WrapperTypeInfo_2>::value().p(),
        );
        // Return the JS value back to V8.
        ReturnValue::<Value>::set_non_empty::<Object>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            v8_wrapper,
        );
    }

    #[inline]
    pub unsafe fn accessor_returning_smi<T: Copy>(info: *const FunctionCallbackInfo<Value>)
    where
        ConcreteBindings: Unwrap<T>,
        T: GetSmiNumber,
    {
        // Preamble.
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        // Unwrap: Get the C++ instance pointer.
        let receiver = <ConcreteBindings as Unwrap<T>>::unwrap(isolate, FunctionCallbackInfo::<Value>::this_(info));
        // Invoke the actual operation.
        let return_value = <T as GetSmiNumber>::get_smi_number(receiver);
        // Return Smi.
        ReturnValue::<Value>::set_u16(&mut FunctionCallbackInfo::<Value>::get_return_value(info), return_value);
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self, state: *mut State) {
        let isolate = BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = PersistentBase::<Context>::get(&raw const (*this).context.base, isolate);
        let p = Context::get_aligned_pointer_from_embedder_data(
            Local::<Context>::arrow(&raw const context),
            EMBEDDER_ID as i32,
            PER_CONTEXT_DATA_TAG,
        ) as *mut PerContextData;
        if !p.is_null() {
            PerContextData::destroy(p);
            rt::operator_delete(p as *mut rt::c_void);
        }
        Context::exit(Local::<Context>::arrow(&raw const context));
        PersistentBase::<Context>::reset(&raw mut (*this).context.base);
    }

    #[inline]
    pub unsafe fn compile_benchmark_script(this: *mut Self, source: *const i8) -> Local<Script> {
        rt::object!(
            handle_scope =
                EscapableHandleScope::construct(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate))
        );
        let context = Self::v8_context(this);
        let v8_source = v8_str(source);
        let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            context,
            v8_source,
            std::ptr::null_mut::<ScriptOrigin>(),
        ));
        EscapableHandleScope::escape::<Script>(handle_scope, script)
    }

    #[inline]
    pub unsafe fn v8_context(this: *mut Self) -> Local<Context> {
        PersistentBase::<Context>::get(
            &raw const (*this).context.base,
            BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBaseVtable<ConcreteBindings> {
    pub destroy: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>),
    pub delete: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>),
    pub run: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub set_up: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *const State),
    pub tear_down: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *const State),
    pub set_up_2: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub tear_down_2: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub benchmark_case: unsafe fn(*mut BindingsBenchmarkBase<ConcreteBindings>, *mut State),
    pub _of: std::marker::PhantomData<ConcreteBindings>,
}

pub static BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBaseVtable<ManagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBaseVtable::<ManagedBindings> {
        destroy: BindingsBenchmarkBase::<ManagedBindings>::destroy,
        delete: |p0| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: BindingsBenchmarkBase::<ManagedBindings>::set_up,
        tear_down_2: BindingsBenchmarkBase::<ManagedBindings>::tear_down_by_pointer,
        benchmark_case: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBaseVtable<UnmanagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BindingsBenchmarkBaseVtable::<UnmanagedBindings> {
        destroy: BindingsBenchmarkBase::<UnmanagedBindings>::destroy,
        delete: |p0| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: BindingsBenchmarkBase::<UnmanagedBindings>::set_up,
        tear_down_2: BindingsBenchmarkBase::<UnmanagedBindings>::tear_down_by_pointer,
        benchmark_case: |p0, p1| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub trait GetWrappableValue<T, U>: Sized {
    unsafe fn get_wrappable_value(data: *mut PerContextData, receiver: *mut T) -> *mut U;
}

pub trait Wrap<T>: Sized {
    unsafe fn wrap(
        isolate: *mut Isolate,
        context: *mut Local<Context>,
        data: *mut PerContextData,
        wrappable: *mut T,
        info: *mut WrapperTypeInfo,
    ) -> Local<Object>;
}

pub trait Unwrap<T>: Sized {
    unsafe fn unwrap(isolate: *mut Isolate, thiz: Local<Object>) -> *mut T;
}

pub trait GetSmiNumber: Sized {
    unsafe fn get_smi_number(this: *mut Self) -> u16;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings {
    pub base: BindingsBenchmarkBase<UnmanagedBindings>,
}

impl UnmanagedBindings {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::construct(this as *mut BindingsBenchmarkBase<Self>);
        *(this as *mut *const rt::Table) = rt::table!(UNMANAGED_BINDINGS_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::destroy(this as *mut BindingsBenchmarkBase<Self>);
    }

    #[inline(always)]
    pub unsafe fn get_wrappable_value(
        data: *mut PerContextData,
        receiver: *mut UnmanagedGlobalWrappable,
    ) -> *mut UnmanagedWrappableValue {
        UnmanagedGlobalWrappable::get_wrappable_value(receiver)
    }

    #[inline(always)]
    pub unsafe fn create_global_wrappable(p1: *mut PerContextData) -> *mut UnmanagedGlobalWrappable {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedGlobalWrappable>()) as *mut UnmanagedGlobalWrappable,
            UnmanagedGlobalWrappable::new(),
        )
    }

    #[inline(always)]
    pub unsafe fn wrap(
        isolate: *mut Isolate,
        context: *mut Local<Context>,
        data: *mut PerContextData,
        wrappable: *mut UnmanagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = get_instance_template_for_context::<UnmanagedWrappableValue>(
            isolate,
            data,
            UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO.p(),
            2,
        );
        let v8_wrapper = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::associate_with_wrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn associate_with_wrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local<Object>,
        info: *mut WrapperTypeInfo,
        wrappable: *mut UnmanagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const v8_wrapper),
            TYPE_OFFSET as i32,
            info as *mut rt::c_void,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const v8_wrapper),
            INSTANCE_OFFSET as i32,
            wrappable as *mut rt::c_void,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        // Set C++ to V8 reference.
        UnmanagedWrappableBase::set_wrapper(wrappable, isolate, Local::<Value>::from_local_object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn unwrap(isolate: *mut Isolate, thiz: Local<Object>) -> *mut UnmanagedGlobalWrappable {
        Object::get_aligned_pointer_from_internal_field(
            Local::<Object>::arrow(&raw const thiz),
            INSTANCE_OFFSET as i32,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        ) as *mut UnmanagedGlobalWrappable
    }

    #[inline]
    pub unsafe fn setup_context_template(object_template: *mut Local<ObjectTemplate>) {
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(object_template), 2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsVtable {
    pub destroy: unsafe fn(*mut UnmanagedBindings),
    pub delete: unsafe fn(*mut UnmanagedBindings),
    pub run: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub set_up: unsafe fn(*mut UnmanagedBindings, *const State),
    pub tear_down: unsafe fn(*mut UnmanagedBindings, *const State),
    pub set_up_2: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub tear_down_2: unsafe fn(*mut UnmanagedBindings, *mut State),
    pub benchmark_case: unsafe fn(*mut UnmanagedBindings, *mut State),
}

pub static UNMANAGED_BINDINGS_VTABLE: rt::Const<(rt::VTable<UnmanagedBindingsVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnmanagedBindingsVtable {
            destroy: UnmanagedBindings::destroy,
            delete: |p0| unsafe {
                UnmanagedBindings::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe {
                BindingsBenchmarkBase::<UnmanagedBindings>::set_up(
                    p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                    p1,
                )
            },
            tear_down_2: |p0, p1| unsafe {
                BindingsBenchmarkBase::<UnmanagedBindings>::tear_down(
                    p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                    p1,
                )
            },
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::forward!(UnmanagedBindings as GetWrappableValue<UnmanagedGlobalWrappable, UnmanagedWrappableValue>: get_wrappable_value(data: *mut PerContextData, receiver: *mut UnmanagedGlobalWrappable) -> *mut UnmanagedWrappableValue = Self::get_wrappable_value);
rt::forward!(UnmanagedBindings as Wrap<UnmanagedWrappableBase>: wrap(isolate: *mut Isolate, context: *mut Local<Context>, data: *mut PerContextData, wrappable: *mut UnmanagedWrappableBase, info: *mut WrapperTypeInfo) -> Local<Object> = Self::wrap);
rt::forward!(UnmanagedBindings as Unwrap<UnmanagedGlobalWrappable>: unwrap(isolate: *mut Isolate, thiz: Local<Object>) -> *mut UnmanagedGlobalWrappable = Self::unwrap);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings {
    pub base: BindingsBenchmarkBase<ManagedBindings>,
}

impl ManagedBindings {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::construct(this as *mut BindingsBenchmarkBase<Self>);
        *(this as *mut *const rt::Table) = rt::table!(MANAGED_BINDINGS_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BindingsBenchmarkBase::<Self>::destroy(this as *mut BindingsBenchmarkBase<Self>);
    }

    #[inline(always)]
    pub unsafe fn get_wrappable_value(
        data: *mut PerContextData,
        receiver: *mut ManagedGlobalWrappable,
    ) -> *mut ManagedWrappableValue {
        ManagedGlobalWrappable::get_wrappable_value(receiver, (*data).allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn create_global_wrappable(per_context_data: *mut PerContextData) -> *mut ManagedGlobalWrappable {
        make_garbage_collected::<
            ManagedGlobalWrappable,
            AllocationDispatcher<ManagedGlobalWrappable, { CanContainMixins::No as i32 }>,
            0,
        >((*per_context_data).allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn wrap(
        isolate: *mut Isolate,
        context: *mut Local<Context>,
        data: *mut PerContextData,
        wrappable: *mut ManagedWrappableBase,
        info: *mut WrapperTypeInfo,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl =
            get_instance_template_for_context::<ManagedWrappableValue>(isolate, data, WRAPPER_TYPE_INFO.p(), 0);
        let v8_wrapper = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const wrapper_instance_tpl),
            *context,
        ));
        Self::associate_with_wrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn associate_with_wrapper(
        isolate: *mut Isolate,
        v8_wrapper: Local<Object>,
        info: *mut WrapperTypeInfo,
        wrappable: *mut ManagedWrappableBase,
    ) {
        // Set V8 to C++ reference.
        Object::wrap_first_v8_internal_wrappable_tag(isolate, &raw const v8_wrapper, wrappable as *mut ObjectWrappable);
        // Set C++ to V8 reference.
        ManagedWrappableBase::set_wrapper(wrappable, isolate, Local::<Value>::from_local_object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn unwrap(isolate: *mut Isolate, thiz: Local<Object>) -> *mut ManagedGlobalWrappable {
        Object::unwrap::<ManagedGlobalWrappable, { cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG }>(
            isolate,
            &raw const thiz,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsVtable {
    pub destroy: unsafe fn(*mut ManagedBindings),
    pub delete: unsafe fn(*mut ManagedBindings),
    pub run: unsafe fn(*mut ManagedBindings, *mut State),
    pub set_up: unsafe fn(*mut ManagedBindings, *const State),
    pub tear_down: unsafe fn(*mut ManagedBindings, *const State),
    pub set_up_2: unsafe fn(*mut ManagedBindings, *mut State),
    pub tear_down_2: unsafe fn(*mut ManagedBindings, *mut State),
    pub benchmark_case: unsafe fn(*mut ManagedBindings, *mut State),
}

pub static MANAGED_BINDINGS_VTABLE: rt::Const<(rt::VTable<ManagedBindingsVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindingsVtable {
        destroy: ManagedBindings::destroy,
        delete: |p0| unsafe {
            ManagedBindings::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::set_up(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        tear_down_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::tear_down(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(ManagedBindings as GetWrappableValue<ManagedGlobalWrappable, ManagedWrappableValue>: get_wrappable_value(data: *mut PerContextData, receiver: *mut ManagedGlobalWrappable) -> *mut ManagedWrappableValue = Self::get_wrappable_value);
rt::forward!(ManagedBindings as Wrap<ManagedWrappableBase>: wrap(isolate: *mut Isolate, context: *mut Local<Context>, data: *mut PerContextData, wrappable: *mut ManagedWrappableBase, info: *mut WrapperTypeInfo) -> Local<Object> = Self::wrap);
rt::forward!(ManagedBindings as Unwrap<ManagedGlobalWrappable>: unwrap(isolate: *mut Isolate, thiz: Local<Object>) -> *mut ManagedGlobalWrappable = Self::unwrap);

pub static SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER: rt::Global<*const i8> = rt::Global::new(
    c"function invoke() { globalThis.accessorReturningWrapper; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningWrapperBenchmark {
    pub base: UnmanagedBindings,
}

impl UnmanagedBindingsAccessorReturningWrapperBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = BindingsBenchmarkBase::<UnmanagedBindings>::v8_context(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
        );
        let script = BindingsBenchmarkBase::<UnmanagedBindings>::compile_benchmark_script(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
            *SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnmanagedBindings::destroy(this as *mut UnmanagedBindings); }
}

pub static BENCHMARK_UNIQ_2_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_unmanaged_bindings_accessor_returning_wrapper_benchmark() {
    *BENCHMARK_UNIQ_2_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                UnmanagedBindingsAccessorReturningWrapperBenchmark,
                default_delete<UnmanagedBindingsAccessorReturningWrapperBenchmark>,
            >,
            UnmanagedBindingsAccessorReturningWrapperBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<UnmanagedBindingsAccessorReturningWrapperBenchmark>()).0,
        ))
    };
}

rt::forward!(UnmanagedBindingsAccessorReturningWrapperBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(UnmanagedBindingsAccessorReturningWrapperBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UnmanagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnmanagedBindings::construct(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) = rt::table!(UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(
                c"UnmanagedBindings/AccessorReturningWrapper".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable {
    pub destroy: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark),
    pub delete: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark),
    pub run: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub set_up: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *const State),
    pub tear_down: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut UnmanagedBindingsAccessorReturningWrapperBenchmark, *mut State),
}

pub static UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable {
        destroy: UnmanagedBindingsAccessorReturningWrapperBenchmark::destroy,
        delete: |p0| unsafe {
            UnmanagedBindingsAccessorReturningWrapperBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::set_up(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>, p1)
        },
        tear_down_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::tear_down(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        benchmark_case: UnmanagedBindingsAccessorReturningWrapperBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningWrapperBenchmark {
    pub base: ManagedBindings,
}

impl ManagedBindingsAccessorReturningWrapperBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase::<ManagedBindings>::v8_context(this as *mut BindingsBenchmarkBase<ManagedBindings>);
        let script = BindingsBenchmarkBase::<ManagedBindings>::compile_benchmark_script(
            this as *mut BindingsBenchmarkBase<ManagedBindings>,
            *SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ManagedBindingsAccessorReturningWrapperBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ManagedBindings::destroy(this as *mut ManagedBindings); }
}

pub static BENCHMARK_UNIQ_3_MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_managed_bindings_accessor_returning_wrapper_benchmark() {
    *BENCHMARK_UNIQ_3_MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                ManagedBindingsAccessorReturningWrapperBenchmark,
                default_delete<ManagedBindingsAccessorReturningWrapperBenchmark>,
            >,
            ManagedBindingsAccessorReturningWrapperBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<ManagedBindingsAccessorReturningWrapperBenchmark>()).0,
        ))
    };
}

rt::forward!(ManagedBindingsAccessorReturningWrapperBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(ManagedBindingsAccessorReturningWrapperBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ManagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ManagedBindings::construct(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) = rt::table!(MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(
                c"ManagedBindings/AccessorReturningWrapper".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningWrapperBenchmarkVtable {
    pub destroy: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark),
    pub delete: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark),
    pub run: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub set_up: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *const State),
    pub tear_down: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut ManagedBindingsAccessorReturningWrapperBenchmark, *mut State),
}

pub static MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<ManagedBindingsAccessorReturningWrapperBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindingsAccessorReturningWrapperBenchmarkVtable {
        destroy: ManagedBindingsAccessorReturningWrapperBenchmark::destroy,
        delete: |p0| unsafe {
            ManagedBindingsAccessorReturningWrapperBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::set_up(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        tear_down_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::tear_down(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        benchmark_case: ManagedBindingsAccessorReturningWrapperBenchmark::benchmark_case,
    },
},));

pub static SCRIPT_INVOCING_ACCESSOR_RETURING_SMI: rt::Global<*const i8> = rt::Global::new(
    c"function invoke() { globalThis.accessorReturningSmi; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningSmiBenchmark {
    pub base: UnmanagedBindings,
}

impl UnmanagedBindingsAccessorReturningSmiBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context = BindingsBenchmarkBase::<UnmanagedBindings>::v8_context(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
        );
        let script = BindingsBenchmarkBase::<UnmanagedBindings>::compile_benchmark_script(
            this as *mut BindingsBenchmarkBase<UnmanagedBindings>,
            *SCRIPT_INVOCING_ACCESSOR_RETURING_SMI.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const UnmanagedBindingsAccessorReturningSmiBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnmanagedBindings::destroy(this as *mut UnmanagedBindings); }
}

pub static BENCHMARK_UNIQ_4_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4_unmanaged_bindings_accessor_returning_smi_benchmark() {
    *BENCHMARK_UNIQ_4_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                UnmanagedBindingsAccessorReturningSmiBenchmark,
                default_delete<UnmanagedBindingsAccessorReturningSmiBenchmark>,
            >,
            UnmanagedBindingsAccessorReturningSmiBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<UnmanagedBindingsAccessorReturningSmiBenchmark>()).0,
        ))
    };
}

rt::forward!(UnmanagedBindingsAccessorReturningSmiBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(UnmanagedBindingsAccessorReturningSmiBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl UnmanagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnmanagedBindings::construct(this as *mut UnmanagedBindings);
        *(this as *mut *const rt::Table) = rt::table!(UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"UnmanagedBindings/AccessorReturningSmi".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningSmiBenchmarkVtable {
    pub destroy: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark),
    pub delete: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark),
    pub run: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub set_up: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *const State),
    pub tear_down: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut UnmanagedBindingsAccessorReturningSmiBenchmark, *mut State),
}

pub static UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<UnmanagedBindingsAccessorReturningSmiBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnmanagedBindingsAccessorReturningSmiBenchmarkVtable {
        destroy: UnmanagedBindingsAccessorReturningSmiBenchmark::destroy,
        delete: |p0| unsafe {
            UnmanagedBindingsAccessorReturningSmiBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::set_up(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>, p1)
        },
        tear_down_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<UnmanagedBindings>::tear_down(
                p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>,
                p1,
            )
        },
        benchmark_case: UnmanagedBindingsAccessorReturningSmiBenchmark::benchmark_case,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningSmiBenchmark {
    pub base: ManagedBindings,
}

impl ManagedBindingsAccessorReturningSmiBenchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let _handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let context =
            BindingsBenchmarkBase::<ManagedBindings>::v8_context(this as *mut BindingsBenchmarkBase<ManagedBindings>);
        let script = BindingsBenchmarkBase::<ManagedBindings>::compile_benchmark_script(
            this as *mut BindingsBenchmarkBase<ManagedBindings>,
            *SCRIPT_INVOCING_ACCESSOR_RETURING_SMI.p(),
        );
        let _benchmark_handle_scope =
            rt::scoped(HandleScope::new(BenchmarkWithIsolate::v8_isolate(this as *mut BenchmarkWithIsolate)));
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            do_not_optimize::<Local<Value>>(&raw mut result);
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ManagedBindingsAccessorReturningSmiBenchmarkVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ManagedBindings::destroy(this as *mut ManagedBindings); }
}

pub static BENCHMARK_UNIQ_5_MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK: rt::Late<*const Benchmark> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5_managed_bindings_accessor_returning_smi_benchmark() {
    *BENCHMARK_UNIQ_5_MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<
                ManagedBindingsAccessorReturningSmiBenchmark,
                default_delete<ManagedBindingsAccessorReturningSmiBenchmark>,
            >,
            ManagedBindingsAccessorReturningSmiBenchmark,
        >(
            &mut rt::scoped(make_unique_2::<ManagedBindingsAccessorReturningSmiBenchmark>()).0,
        ))
    };
}

rt::forward!(ManagedBindingsAccessorReturningSmiBenchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(ManagedBindingsAccessorReturningSmiBenchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ManagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ManagedBindings::construct(this as *mut ManagedBindings);
        *(this as *mut *const rt::Table) = rt::table!(MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"ManagedBindings/AccessorReturningSmi".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningSmiBenchmarkVtable {
    pub destroy: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark),
    pub delete: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark),
    pub run: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub set_up: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *const State),
    pub tear_down: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *const State),
    pub set_up_2: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut ManagedBindingsAccessorReturningSmiBenchmark, *mut State),
}

pub static MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE: rt::Const<(
    rt::VTable<ManagedBindingsAccessorReturningSmiBenchmarkVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ManagedBindingsAccessorReturningSmiBenchmarkVtable {
        destroy: ManagedBindingsAccessorReturningSmiBenchmark::destroy,
        delete: |p0| unsafe {
            ManagedBindingsAccessorReturningSmiBenchmark::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::set_up(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        tear_down_2: |p0, p1| unsafe {
            BindingsBenchmarkBase::<ManagedBindings>::tear_down(p0 as *mut BindingsBenchmarkBase<ManagedBindings>, p1)
        },
        benchmark_case: ManagedBindingsAccessorReturningSmiBenchmark::benchmark_case,
    },
},));
