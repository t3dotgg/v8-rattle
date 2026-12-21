// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/bindings.cc

use std::marker::PhantomData;
use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::Context;
use crate::include::v8_cppgc::TraceTraitTracedReference;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{EscapableHandleScope, HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{
    EMBEDDER_DATA_TYPE_TAG_DEFAULT, NONE, Object, ObjectWrappable, ObjectWrapperTypeInfo, SideEffectType,
};
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_traced_handle::TracedReference;
use crate::include::v8_value::Value;
use crate::include::v8_weak_callback_info::{WeakCallbackInfo, WeakCallbackType};
use crate::lib::map::{MapObjectTemplate, eq};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::TreeNodeObjectTemplate;
use crate::src::base::logging::check;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::benchmark_utils::{BenchmarkWithIsolate, EMBEDDER_ID, INSTANCE_OFFSET, TYPE_OFFSET};
use crate::test_::benchmarks::cpp::copies::lib::memory::{
    make_unique_managed_bindings_accessor_returning_smi_benchmark,
    make_unique_managed_bindings_accessor_returning_wrapper_benchmark,
    make_unique_unmanaged_bindings_accessor_returning_smi_benchmark,
    make_unique_unmanaged_bindings_accessor_returning_wrapper_benchmark,
};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::utils::do_not_optimize;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::{Place as _, Ptr, Text as _};

pub const PER_CONTEXT_DATA_TAG: u16 = 1;

pub unsafe fn v8_str(x: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), x, NewStringType::Normal, -1)).to_local_checked()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrapperTypeInfo {
    pub base: ObjectWrapperTypeInfo,
    pub embedder_id: u16,
}

rt::derives!(WrapperTypeInfo, base: ObjectWrapperTypeInfo);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerContextData {
    pub allocation_handle: Ptr<AllocationHandle>,
    pub object_templates: MapObjectTemplate,
}

impl PerContextData {
    #[inline]
    pub unsafe fn destroy(&self) { self.object_templates.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableBase {
    pub base: ObjectWrappable,
    pub wrapper: TracedReference<Value>,
}

rt::derives!(ManagedWrappableBase, base: ObjectWrappable);

impl ManagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ObjectWrappable::new(), wrapper: TracedReference::new() };
        this.vptr = Ptr::new(rt::table!(MANAGED_WRAPPABLE_BASE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectWrappable::destroy(self); }

    #[inline]
    pub unsafe fn set_wrapper(&self, isolate: Ptr<Isolate>, value: Local<Value>) {
        self.wrapper.reset(isolate, value.p());
    }

    #[inline]
    pub unsafe fn get_human_readable_name(&self) -> Ptr<i8> { c"ManagedWrappableBase".p() }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Value>>>(self.wrapper.p());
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
        type_info: ptr::null(),
        slots: ManagedWrappableBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe { (*p0).get_human_readable_name().raw() as *const i8 },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
                p_.raw() as *const ObjectWrapperTypeInfo
            },
            trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        },
    },));

rt::forward!(ManagedWrappableBase as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedWrappableValue {
    pub base: ManagedWrappableBase,
}

rt::derives!(ManagedWrappableValue, base: ManagedWrappableBase);

impl ManagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_WRAPPABLE_VALUE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<ManagedWrappableValueVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ManagedWrappableBase::destroy(self); }
}

rt::forward!(ManagedWrappableValue as New: new() -> Self = Self::new);

impl ManagedWrappableValue {
    #[inline]
    pub unsafe fn get_wrapper_type_info(&self) -> Ptr<ObjectWrapperTypeInfo> { WRAPPER_TYPE_INFO.p().cast() }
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
        type_info: ptr::null(),
        slots: ManagedWrappableValueVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe {
                Ptr::new(p0 as *mut ManagedWrappableBase).get_human_readable_name().raw() as *const i8
            },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = (*p0).get_wrapper_type_info();
                p_.raw() as *const ObjectWrapperTypeInfo
            },
            trace: |p0, p1| unsafe { Ptr::new(p0 as *mut ManagedWrappableBase).trace(Ptr::new(p1)) },
        },
    },));

pub static WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

rt::forward!(ManagedWrappableValue as WrapperTypeInfo_2: value() -> &'static rt::Global<WrapperTypeInfo> = &WRAPPER_TYPE_INFO);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedGlobalWrappable {
    pub base: ManagedWrappableBase,
}

rt::derives!(ManagedGlobalWrappable, base: ManagedWrappableBase);

impl ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ManagedWrappableBase::new() };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_GLOBAL_WRAPPABLE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<ManagedGlobalWrappableVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ManagedWrappableBase::destroy(self); }
}

rt::forward!(ManagedGlobalWrappable as New: new() -> Self = Self::new);

impl ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn get_wrapper_type_info(&self) -> Ptr<WrapperTypeInfo> {
        MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p()
    }

    #[inline]
    pub unsafe fn get_wrappable_value(&self, allocation_handle: Ptr<AllocationHandle>) -> Ptr<ManagedWrappableValue> {
        make_garbage_collected::<ManagedWrappableValue>(allocation_handle)
    }

    #[inline]
    pub unsafe fn get_smi_number(&self) -> u16 { 17 }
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
        type_info: ptr::null(),
        slots: ManagedGlobalWrappableVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_human_readable_name: |p0| unsafe {
                Ptr::new(p0 as *mut ManagedWrappableBase).get_human_readable_name().raw() as *const i8
            },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = (*p0).get_wrapper_type_info();
                p_.raw() as *const WrapperTypeInfo
            },
            trace: |p0, p1| unsafe { Ptr::new(p0 as *mut ManagedWrappableBase).trace(Ptr::new(p1)) },
        },
    },));

pub static MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableBase {
    pub vptr: Ptr<rt::Table>,
    pub wrapper: Global<Value>,
}

impl UnmanagedWrappableBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: Ptr::new(rt::table!(UNMANAGED_WRAPPABLE_BASE_VTABLE)), wrapper: Global::new() }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnmanagedWrappableBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNMANAGED_WRAPPABLE_BASE_VTABLE));
        self.wrapper.destroy();
    }

    #[inline]
    pub unsafe fn set_wrapper(&self, isolate: Ptr<Isolate>, value: Local<Value>) {
        self.wrapper.reset_with_isolate(isolate, value.p());
        self.wrapper.set_weak_with_parameter::<Self>(
            self.p(),
            Some(Self::first_weak_callback_plain),
            WeakCallbackType::Parameter,
        );
    }

    #[inline]
    pub unsafe fn first_weak_callback(data: Ptr<WeakCallbackInfo<Self>>) {
        let wrappable = data.get_parameter();
        wrappable.wrapper.reset();
        data.set_second_pass_callback(Some(Self::second_weak_callback_plain));
    }

    pub unsafe fn first_weak_callback_plain(p0: *const WeakCallbackInfo<Self>) {
        Self::first_weak_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn second_weak_callback(data: Ptr<WeakCallbackInfo<Self>>) {
        let wrappable = data.get_parameter();
        if !wrappable.is_null() {
            wrappable.delete();
        }
    }

    pub unsafe fn second_weak_callback_plain(p0: *const WeakCallbackInfo<Self>) {
        Self::second_weak_callback(Ptr::new(p0))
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
        type_info: ptr::null(),
        slots: UnmanagedWrappableBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_wrapper_type_info: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedWrappableValue {
    pub base: UnmanagedWrappableBase,
}

rt::derives!(UnmanagedWrappableValue, base: UnmanagedWrappableBase);

impl UnmanagedWrappableValue {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.vptr = Ptr::new(rt::table!(UNMANAGED_WRAPPABLE_VALUE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnmanagedWrappableBase::destroy(self); }

    #[inline]
    pub unsafe fn get_wrapper_type_info(&self) -> Ptr<WrapperTypeInfo> {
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
        type_info: ptr::null(),
        slots: UnmanagedWrappableValueVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = (*p0).get_wrapper_type_info();
                p_.raw()
            },
        },
    },));

pub static UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

rt::forward!(UnmanagedWrappableValue as WrapperTypeInfo_2: value() -> &'static rt::Global<WrapperTypeInfo> = &UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedGlobalWrappable {
    pub base: UnmanagedWrappableBase,
}

rt::derives!(UnmanagedGlobalWrappable, base: UnmanagedWrappableBase);

impl UnmanagedGlobalWrappable {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: UnmanagedWrappableBase::new() };
        this.vptr = Ptr::new(rt::table!(UNMANAGED_GLOBAL_WRAPPABLE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnmanagedWrappableBase::destroy(self); }

    #[inline]
    pub unsafe fn get_wrapper_type_info(&self) -> Ptr<WrapperTypeInfo> {
        UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p()
    }

    #[inline]
    pub unsafe fn get_wrappable_value(&self) -> Ptr<UnmanagedWrappableValue> {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedWrappableValue>()).cast::<UnmanagedWrappableValue>(),
            UnmanagedWrappableValue::new(),
        )
    }

    #[inline]
    pub unsafe fn get_smi_number(&self) -> u16 { 17 }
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
        type_info: ptr::null(),
        slots: UnmanagedGlobalWrappableVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_wrapper_type_info: |p0| unsafe {
                let p_ = (*p0).get_wrapper_type_info();
                p_.raw()
            },
        },
    },));

pub static UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO: rt::Global<WrapperTypeInfo> = rt::Global::zeroed();

pub trait WrapperTypeInfo_2: Sized {
    unsafe fn value() -> &'static rt::Global<WrapperTypeInfo>;
}

pub unsafe fn get_instance_template_for_context<WrappableValueType: Copy>(
    isolate: Ptr<Isolate>,
    data: Ptr<PerContextData>,
    wrapper_type_info: Ptr<WrapperTypeInfo>,
    number_of_internal_fields: i32,
) -> Local<ObjectTemplate>
where
    WrappableValueType: WrapperTypeInfo_2,
{
    let it = data.object_templates.find_mut(Ptr::to(&mut <WrappableValueType as WrapperTypeInfo_2>::value().p()));
    let instance_tpl: Local<ObjectTemplate> = if eq(it, data.object_templates.end_mut()) {
        let function_template = FunctionTemplate::make(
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
        let object_template = function_template.instance_template();
        object_template.set_internal_field_count(number_of_internal_fields);
        data.object_templates.emplace::<Ptr<WrapperTypeInfo>, Global<ObjectTemplate>, _, TreeNodeObjectTemplate, allocator<TreeNodeObjectTemplate>>(Ptr::to(&mut <WrappableValueType as WrapperTypeInfo_2>::value().p()), Ptr::to(&mut rt::scoped(Global::with_isolate(isolate, object_template)).0));
        object_template
    } else {
        it.second.get(isolate)
    };
    instance_tpl
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingsBenchmarkBase<ConcreteBindings> {
    pub base: BenchmarkWithIsolate,
    pub context: Global<Context>,
    pub _of: PhantomData<ConcreteBindings>,
}

rt::derives!([ConcreteBindings: Copy] BindingsBenchmarkBase<ConcreteBindings>, base: BenchmarkWithIsolate);

impl BindingsBenchmarkBase<ManagedBindings> {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithIsolate::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE));
        self.m().context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE));
        self.context.destroy();
        BenchmarkWithIsolate::destroy(self);
    }

    pub unsafe fn accessor_returning_wrapper_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_wrapper::<ManagedGlobalWrappable, ManagedWrappableValue, ManagedWrappableBase>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn accessor_returning_smi(info: Ptr<FunctionCallbackInfo<Value>>) {
        // Preamble.
        let isolate = info.get_isolate();
        // Unwrap: Get the C++ instance pointer.
        let receiver = ManagedBindings::unwrap(isolate, info.this_());
        // Invoke the actual operation.
        let return_value = receiver.get_smi_number();
        // Return Smi.
        Ptr::to(&mut info.get_return_value()).set_u16(return_value);
    }

    pub unsafe fn accessor_returning_smi_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_smi(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_up(&self, state: Ptr<State>) {
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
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
        let object_template = proxy_template_function.instance_template();
        object_template.set_accessor_property(
            Local::from_local(v8_str(c"accessorReturningWrapper".p())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_wrapper_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            Local::new(),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(v8_str(c"accessorReturningSmi".p())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_smi_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            Local::new(),
            NONE,
        );
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()).cast::<PerContextData>();
        per_context_data.m().allocation_handle = self.allocation_handle();
        per_context_data.object_templates.construct();
        context.set_aligned_pointer_in_embedder_data_v2_void(0, per_context_data.cast(), PER_CONTEXT_DATA_TAG);
        let global_wrappable = ManagedBindings::create_global_wrappable(per_context_data);
        check!(context.global().is_api_wrapper(), c"context->Global()->IsApiWrapper()");
        ManagedBindings::associate_with_wrapper(
            isolate,
            context.global(),
            MANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p(),
            global_wrappable.cast(),
        );
        self.context.reset_with_isolate(isolate, context.p());
        context.enter();
    }
}

impl BindingsBenchmarkBase<UnmanagedBindings> {
    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithIsolate::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE));
        self.m().context = Global::<Context>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE));
        self.context.destroy();
        BenchmarkWithIsolate::destroy(self);
    }

    pub unsafe fn accessor_returning_wrapper_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_wrapper::<UnmanagedGlobalWrappable, UnmanagedWrappableValue, UnmanagedWrappableBase>(
            Ptr::new(p0),
        )
    }

    #[inline]
    pub unsafe fn accessor_returning_smi(info: Ptr<FunctionCallbackInfo<Value>>) {
        // Preamble.
        let isolate = info.get_isolate();
        // Unwrap: Get the C++ instance pointer.
        let receiver = UnmanagedBindings::unwrap(isolate, info.this_());
        // Invoke the actual operation.
        let return_value = receiver.get_smi_number();
        // Return Smi.
        Ptr::to(&mut info.get_return_value()).set_u16(return_value);
    }

    pub unsafe fn accessor_returning_smi_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::accessor_returning_smi(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn set_up(&self, state: Ptr<State>) {
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let proxy_template_function = FunctionTemplate::make(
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
        let mut object_template = proxy_template_function.instance_template();
        UnmanagedBindings::setup_context_template(object_template.p());
        object_template.set_accessor_property(
            Local::from_local(v8_str(c"accessorReturningWrapper".p())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_wrapper_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            Local::new(),
            NONE,
        );
        object_template.set_accessor_property(
            Local::from_local(v8_str(c"accessorReturningSmi".p())),
            FunctionTemplate::make(
                isolate,
                Some(Self::accessor_returning_smi_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            ),
            Local::new(),
            NONE,
        );
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(object_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let per_context_data = rt::operator_new(size_of::<PerContextData>()).cast::<PerContextData>();
        per_context_data.m().allocation_handle = self.allocation_handle();
        per_context_data.object_templates.construct();
        context.set_aligned_pointer_in_embedder_data_v2_void(0, per_context_data.cast(), PER_CONTEXT_DATA_TAG);
        let global_wrappable = UnmanagedBindings::create_global_wrappable(per_context_data);
        check!(context.global().is_api_wrapper(), c"context->Global()->IsApiWrapper()");
        UnmanagedBindings::associate_with_wrapper(
            isolate,
            context.global(),
            UNMANAGED_GLOBAL_WRAPPABLE_WRAPPER_TYPE_INFO.p(),
            global_wrappable.cast(),
        );
        self.context.reset_with_isolate(isolate, context.p());
        context.enter();
    }
}

impl<ConcreteBindings: Copy> BindingsBenchmarkBase<ConcreteBindings> {
    #[inline]
    pub unsafe fn accessor_returning_wrapper<T: Copy, U: Copy, V: Copy>(info: Ptr<FunctionCallbackInfo<Value>>)
    where
        ConcreteBindings: Unwrap<T> + GetWrappableValue<T, U> + Wrap<V>,
        U: WrapperTypeInfo_2,
    {
        // Preamble.
        let isolate = info.get_isolate();
        let mut ctx = isolate.get_current_context();
        let data = ctx
            .get_aligned_pointer_from_embedder_data(EMBEDDER_ID as i32, PER_CONTEXT_DATA_TAG)
            .cast::<PerContextData>();
        // Unwrap: Get the C++ instance pointer.
        let receiver = <ConcreteBindings as Unwrap<T>>::unwrap(isolate, info.this_());
        // Invoke the actual operation.
        let return_value = <ConcreteBindings as GetWrappableValue<T, U>>::get_wrappable_value(data, receiver);
        // Wrap the C++ value with a JS value.
        let v8_wrapper = <ConcreteBindings as Wrap<V>>::wrap(
            isolate,
            ctx.p(),
            data,
            return_value.cast(),
            <U as WrapperTypeInfo_2>::value().p(),
        );
        // Return the JS value back to V8.
        Ptr::to(&mut info.get_return_value()).set_non_empty(v8_wrapper);
    }

    #[inline]
    pub unsafe fn tear_down(&self, state: Ptr<State>) {
        let isolate = self.v8_isolate();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = self.context.get(isolate);
        let p = context
            .get_aligned_pointer_from_embedder_data(EMBEDDER_ID as i32, PER_CONTEXT_DATA_TAG)
            .cast::<PerContextData>();
        if !p.is_null() {
            p.destroy();
            rt::operator_delete(p.cast::<rt::c_void>());
        }
        context.exit();
        self.context.reset();
    }

    #[inline]
    pub unsafe fn compile_benchmark_script(&self, source: Ptr<i8>) -> Local<Script> {
        rt::object!(handle_scope = EscapableHandleScope::construct(self.v8_isolate()));
        let context = self.v8_context();
        let v8_source = v8_str(source);
        let script = Ptr::to(&mut Script::compile(context, v8_source, Ptr::null())).to_local_checked();
        handle_scope.escape(script)
    }

    #[inline]
    pub unsafe fn v8_context(&self) -> Local<Context> { self.context.get(self.v8_isolate()) }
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
    pub _of: PhantomData<ConcreteBindings>,
}

pub static BINDINGS_BENCHMARK_BASE_MANAGED_BINDINGS_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBaseVtable<ManagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BindingsBenchmarkBaseVtable::<ManagedBindings> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { (*p0).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub static BINDINGS_BENCHMARK_BASE_UNMANAGED_BINDINGS_VTABLE: rt::Const<(
    rt::VTable<BindingsBenchmarkBaseVtable<UnmanagedBindings>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BindingsBenchmarkBaseVtable::<UnmanagedBindings> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { (*p0).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { (*p0).tear_down(Ptr::new(p1)) },
        benchmark_case: |p0, p1| rt::pure_virtual(),
        _of: PhantomData,
    },
},));

pub trait GetWrappableValue<T, U>: Sized {
    unsafe fn get_wrappable_value(data: Ptr<PerContextData>, receiver: Ptr<T>) -> Ptr<U>;
}

pub trait Wrap<T>: Sized {
    unsafe fn wrap(
        isolate: Ptr<Isolate>,
        context: Ptr<Local<Context>>,
        data: Ptr<PerContextData>,
        wrappable: Ptr<T>,
        info: Ptr<WrapperTypeInfo>,
    ) -> Local<Object>;
}

pub trait Unwrap<T>: Sized {
    unsafe fn unwrap(isolate: Ptr<Isolate>, thiz: Local<Object>) -> Ptr<T>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindings {
    pub base: BindingsBenchmarkBase<UnmanagedBindings>,
}

rt::derives!(UnmanagedBindings, base: BindingsBenchmarkBase<UnmanagedBindings>);

impl UnmanagedBindings {
    #[inline]
    pub unsafe fn construct(&self) {
        BindingsBenchmarkBase::<Self>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(UNMANAGED_BINDINGS_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BindingsBenchmarkBase::<Self>::destroy(self); }

    #[inline(always)]
    pub unsafe fn get_wrappable_value(
        data: Ptr<PerContextData>,
        receiver: Ptr<UnmanagedGlobalWrappable>,
    ) -> Ptr<UnmanagedWrappableValue> {
        receiver.get_wrappable_value()
    }

    #[inline(always)]
    pub unsafe fn create_global_wrappable(p1: Ptr<PerContextData>) -> Ptr<UnmanagedGlobalWrappable> {
        rt::new_at(
            rt::operator_new(size_of::<UnmanagedGlobalWrappable>()).cast::<UnmanagedGlobalWrappable>(),
            UnmanagedGlobalWrappable::new(),
        )
    }

    #[inline(always)]
    pub unsafe fn wrap(
        isolate: Ptr<Isolate>,
        context: Ptr<Local<Context>>,
        data: Ptr<PerContextData>,
        wrappable: Ptr<UnmanagedWrappableBase>,
        info: Ptr<WrapperTypeInfo>,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl = get_instance_template_for_context::<UnmanagedWrappableValue>(
            isolate,
            data,
            UNMANAGED_WRAPPABLE_VALUE_WRAPPER_TYPE_INFO.p(),
            2,
        );
        let v8_wrapper = Ptr::to(&mut wrapper_instance_tpl.new_instance(*context)).to_local_checked();
        Self::associate_with_wrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn associate_with_wrapper(
        isolate: Ptr<Isolate>,
        v8_wrapper: Local<Object>,
        info: Ptr<WrapperTypeInfo>,
        wrappable: Ptr<UnmanagedWrappableBase>,
    ) {
        // Set V8 to C++ reference.
        v8_wrapper.set_aligned_pointer_in_internal_field(
            TYPE_OFFSET as i32,
            info.cast(),
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        v8_wrapper.set_aligned_pointer_in_internal_field(
            INSTANCE_OFFSET as i32,
            wrappable.cast(),
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        // Set C++ to V8 reference.
        wrappable.set_wrapper(isolate, Local::from_local_object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn unwrap(isolate: Ptr<Isolate>, thiz: Local<Object>) -> Ptr<UnmanagedGlobalWrappable> {
        thiz.get_aligned_pointer_from_internal_field(INSTANCE_OFFSET as i32, EMBEDDER_DATA_TYPE_TAG_DEFAULT).cast()
    }

    #[inline]
    pub unsafe fn setup_context_template(object_template: Ptr<Local<ObjectTemplate>>) {
        object_template.set_internal_field_count(2);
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
        type_info: ptr::null(),
        slots: UnmanagedBindingsVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).set_up(Ptr::new(p1))
            },
            tear_down_2: |p0, p1| unsafe {
                Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).tear_down(Ptr::new(p1))
            },
            benchmark_case: |p0, p1| rt::pure_virtual(),
        },
    },));

rt::forward!(UnmanagedBindings as GetWrappableValue<UnmanagedGlobalWrappable, UnmanagedWrappableValue>: get_wrappable_value(data: Ptr<PerContextData>, receiver: Ptr<UnmanagedGlobalWrappable>) -> Ptr<UnmanagedWrappableValue> = Self::get_wrappable_value);
rt::forward!(UnmanagedBindings as Wrap<UnmanagedWrappableBase>: wrap(isolate: Ptr<Isolate>, context: Ptr<Local<Context>>, data: Ptr<PerContextData>, wrappable: Ptr<UnmanagedWrappableBase>, info: Ptr<WrapperTypeInfo>) -> Local<Object> = Self::wrap);
rt::forward!(UnmanagedBindings as Unwrap<UnmanagedGlobalWrappable>: unwrap(isolate: Ptr<Isolate>, thiz: Local<Object>) -> Ptr<UnmanagedGlobalWrappable> = Self::unwrap);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindings {
    pub base: BindingsBenchmarkBase<ManagedBindings>,
}

rt::derives!(ManagedBindings, base: BindingsBenchmarkBase<ManagedBindings>);

impl ManagedBindings {
    #[inline]
    pub unsafe fn construct(&self) {
        BindingsBenchmarkBase::<Self>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MANAGED_BINDINGS_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BindingsBenchmarkBase::<Self>::destroy(self); }

    #[inline(always)]
    pub unsafe fn get_wrappable_value(
        data: Ptr<PerContextData>,
        receiver: Ptr<ManagedGlobalWrappable>,
    ) -> Ptr<ManagedWrappableValue> {
        receiver.get_wrappable_value(data.allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn create_global_wrappable(per_context_data: Ptr<PerContextData>) -> Ptr<ManagedGlobalWrappable> {
        make_garbage_collected::<ManagedGlobalWrappable>(per_context_data.allocation_handle)
    }

    #[inline(always)]
    pub unsafe fn wrap(
        isolate: Ptr<Isolate>,
        context: Ptr<Local<Context>>,
        data: Ptr<PerContextData>,
        wrappable: Ptr<ManagedWrappableBase>,
        info: Ptr<WrapperTypeInfo>,
    ) -> Local<Object> {
        // Allocate a new JS wrapper.
        let wrapper_instance_tpl =
            get_instance_template_for_context::<ManagedWrappableValue>(isolate, data, WRAPPER_TYPE_INFO.p(), 0);
        let v8_wrapper = Ptr::to(&mut wrapper_instance_tpl.new_instance(*context)).to_local_checked();
        Self::associate_with_wrapper(isolate, v8_wrapper, info, wrappable);
        v8_wrapper
    }

    #[inline(always)]
    pub unsafe fn associate_with_wrapper(
        isolate: Ptr<Isolate>,
        v8_wrapper: Local<Object>,
        info: Ptr<WrapperTypeInfo>,
        wrappable: Ptr<ManagedWrappableBase>,
    ) {
        // Set V8 to C++ reference.
        Object::wrap_first_v8_internal_wrappable_tag(isolate, v8_wrapper.p(), wrappable.cast());
        // Set C++ to V8 reference.
        wrappable.set_wrapper(isolate, Local::from_local_object(v8_wrapper));
    }

    #[inline(always)]
    pub unsafe fn unwrap(isolate: Ptr<Isolate>, thiz: Local<Object>) -> Ptr<ManagedGlobalWrappable> {
        Object::unwrap::<{ cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG }, ManagedGlobalWrappable>(
            isolate,
            thiz.p(),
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
    type_info: ptr::null(),
    slots: ManagedBindingsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).tear_down(Ptr::new(p1))
        },
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));

rt::forward!(ManagedBindings as GetWrappableValue<ManagedGlobalWrappable, ManagedWrappableValue>: get_wrappable_value(data: Ptr<PerContextData>, receiver: Ptr<ManagedGlobalWrappable>) -> Ptr<ManagedWrappableValue> = Self::get_wrappable_value);
rt::forward!(ManagedBindings as Wrap<ManagedWrappableBase>: wrap(isolate: Ptr<Isolate>, context: Ptr<Local<Context>>, data: Ptr<PerContextData>, wrappable: Ptr<ManagedWrappableBase>, info: Ptr<WrapperTypeInfo>) -> Local<Object> = Self::wrap);
rt::forward!(ManagedBindings as Unwrap<ManagedGlobalWrappable>: unwrap(isolate: Ptr<Isolate>, thiz: Local<Object>) -> Ptr<ManagedGlobalWrappable> = Self::unwrap);

pub static SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function invoke() { globalThis.accessorReturningWrapper; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningWrapperBenchmark {
    pub base: UnmanagedBindings,
}

rt::derives!(UnmanagedBindingsAccessorReturningWrapperBenchmark, base: UnmanagedBindings);

impl UnmanagedBindingsAccessorReturningWrapperBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script = self.compile_benchmark_script(*SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER.p());
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnmanagedBindings::destroy(self); }
}

pub static BENCHMARK_UNIQ_2_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_unmanaged_bindings_accessor_returning_wrapper_benchmark() {
    *BENCHMARK_UNIQ_2_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_unmanaged_bindings_accessor_returning_wrapper_benchmark()).0,
        )))
    };
}

impl UnmanagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        UnmanagedBindings::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNMANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"UnmanagedBindings/AccessorReturningWrapper".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: UnmanagedBindingsAccessorReturningWrapperBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).set_up(Ptr::new(p1))
        },
        tear_down_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).tear_down(Ptr::new(p1))
        },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningWrapperBenchmark {
    pub base: ManagedBindings,
}

rt::derives!(ManagedBindingsAccessorReturningWrapperBenchmark, base: ManagedBindings);

impl ManagedBindingsAccessorReturningWrapperBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script = self.compile_benchmark_script(*SCRIPT_INVOCING_ACCESSOR_RETURING_WRAPPER.p());
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ManagedBindingsAccessorReturningWrapperBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ManagedBindings::destroy(self); }
}

pub static BENCHMARK_UNIQ_3_MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_3_managed_bindings_accessor_returning_wrapper_benchmark() {
    *BENCHMARK_UNIQ_3_MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_managed_bindings_accessor_returning_wrapper_benchmark()).0,
        )))
    };
}

impl ManagedBindingsAccessorReturningWrapperBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        ManagedBindings::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_BINDINGS_ACCESSOR_RETURNING_WRAPPER_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"ManagedBindings/AccessorReturningWrapper".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: ManagedBindingsAccessorReturningWrapperBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).tear_down(Ptr::new(p1))
        },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

pub static SCRIPT_INVOCING_ACCESSOR_RETURING_SMI: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(
    c"function invoke() { globalThis.accessorReturningSmi; }for (var i =0; i < 1_000; i++) invoke();".as_ptr(),
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnmanagedBindingsAccessorReturningSmiBenchmark {
    pub base: UnmanagedBindings,
}

rt::derives!(UnmanagedBindingsAccessorReturningSmiBenchmark, base: UnmanagedBindings);

impl UnmanagedBindingsAccessorReturningSmiBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script = self.compile_benchmark_script(*SCRIPT_INVOCING_ACCESSOR_RETURING_SMI.p());
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<UnmanagedBindingsAccessorReturningSmiBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnmanagedBindings::destroy(self); }
}

pub static BENCHMARK_UNIQ_4_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_4_unmanaged_bindings_accessor_returning_smi_benchmark() {
    *BENCHMARK_UNIQ_4_UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_unmanaged_bindings_accessor_returning_smi_benchmark()).0,
        )))
    };
}

impl UnmanagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        UnmanagedBindings::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(UNMANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"UnmanagedBindings/AccessorReturningSmi".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: UnmanagedBindingsAccessorReturningSmiBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).set_up(Ptr::new(p1))
        },
        tear_down_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<UnmanagedBindings>).tear_down(Ptr::new(p1))
        },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManagedBindingsAccessorReturningSmiBenchmark {
    pub base: ManagedBindings,
}

rt::derives!(ManagedBindingsAccessorReturningSmiBenchmark, base: ManagedBindings);

impl ManagedBindingsAccessorReturningSmiBenchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let _handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let context = self.v8_context();
        let script = self.compile_benchmark_script(*SCRIPT_INVOCING_ACCESSOR_RETURING_SMI.p());
        let _benchmark_handle_scope = rt::scoped(HandleScope::new(self.v8_isolate()));
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            let mut result = Ptr::to(&mut script.run(context)).to_local_checked();
            do_not_optimize(result.p());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ManagedBindingsAccessorReturningSmiBenchmarkVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ManagedBindings::destroy(self); }
}

pub static BENCHMARK_UNIQ_5_MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK: rt::Late<Ptr<Benchmark>> =
    rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_5_managed_bindings_accessor_returning_smi_benchmark() {
    *BENCHMARK_UNIQ_5_MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_managed_bindings_accessor_returning_smi_benchmark()).0,
        )))
    };
}

impl ManagedBindingsAccessorReturningSmiBenchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        ManagedBindings::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MANAGED_BINDINGS_ACCESSOR_RETURNING_SMI_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"ManagedBindings/AccessorReturningSmi".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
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
    type_info: ptr::null(),
    slots: ManagedBindingsAccessorReturningSmiBenchmarkVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe {
            Ptr::new(p0 as *mut BindingsBenchmarkBase<ManagedBindings>).tear_down(Ptr::new(p1))
        },
        benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
    },
},));
