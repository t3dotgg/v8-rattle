// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-deserializer.cc, src/snapshot/context-deserializer.h

use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_snapshot::{DeserializeAPIWrapperCallback, StartupData};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::assert_scope::{DisallowCompilation, DisallowJavascriptExecution};
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_JSGlobalProxy, DirectHandle_JSObject, DirectHandle_NativeContext,
    DirectHandle_Object, HandleScope, direct_handle_Map,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Context, MaybeDirectHandle_Object};
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::casting::{
    Cast_Context_Object_DirectHandle, Cast_HeapObject_HeapObject_Handle, Cast_JSObject_HeapObject_DirectHandle,
    Cast_JSObject_HeapObject_Handle, Cast_NativeContext_c42d,
};
use crate::src::objects::heap_object::{HeapObject, IsJSObject_Tagged_HeapObject};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::deserializer::{Deserializer_Isolate, deserializer_isolate_snapshot_trust_level};
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializerDeserializer};
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::utils::PrintF;

impl ContextDeserializer {
    // static
    pub unsafe fn DeserializeContext(
        isolate: *mut Isolate,
        data: *const SnapshotData,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle_JSGlobalProxy,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle_Context {
        let mut trace_event_unique_category_group_enabled22: *const u8 =
            Acquire_Load_isize(ContextDeserializer_DeserializeContext_trace_event_unique_atomic22.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled22.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled22 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8".as_ptr()
            );
            Release_Store_isize(
                ContextDeserializer_DeserializeContext_trace_event_unique_atomic22.p(),
                trace_event_unique_category_group_enabled22 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer22 = ScopedTracer::new();
        let _trace_event_unique_tracer22 = rt::guard(&raw mut trace_event_unique_tracer22);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled22 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled22,
                c"V8.DeserializeContext".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer22,
                trace_event_unique_category_group_enabled22,
                c"V8.DeserializeContext".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let mut histogram_timer = rt::room!(NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            &raw mut histogram_timer,
            Counters::snapshot_deserialize_context(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(&raw mut histogram_timer);
        rt::large!(d, Self);
        Self::ctor(d, isolate, data, can_rehash);
        let _d = rt::guard(d);
        let maybe_result = Self::Deserialize(d, isolate, global_proxy, embedder_fields_deserializer);
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotData::RawData(data).size() as i32;
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(
                c"[Deserializing context #%zu (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(context_index, bytes, ms),
            );
        }
        let mut result = DirectHandle_Object::new();
        if !maybe_result.ToHandle_Object(&raw mut result) {
            return MaybeDirectHandle_Context::new();
        }
        MaybeDirectHandle_Context::new_Context(Cast_Context_Object_DirectHandle(
            result,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

pub static ContextDeserializer_DeserializeContext_trace_event_unique_atomic22: rt::Global<isize> = rt::Global::new(0);

impl ContextDeserializer {
    pub unsafe fn Deserialize(
        this: *mut Self,
        isolate: *mut Isolate,
        global_proxy: DirectHandle_JSGlobalProxy,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle_Object {
        // Replace serialized references to the global proxy and its map with the
        // given global proxy and its map.
        Deserializer_Isolate::AddAttachedObject(
            this as *mut Deserializer_Isolate,
            DirectHandle_HeapObject::new_JSGlobalProxy(global_proxy),
        );
        Deserializer_Isolate::AddAttachedObject(
            this as *mut Deserializer_Isolate,
            DirectHandle_HeapObject::new_Map(direct_handle_Map(
                HeapObject::map(&raw const (*global_proxy.op_arrow().op_arrow().op_arrow()).base.base.base.base.base),
                isolate,
            )),
        );
        let mut result = DirectHandle_Object::new();
        // There's no code deserialized here. If this assert fires then that's
        // changed and logging should be added to notify the profiler et al. of
        // the new code, which also has to be flushed from instruction cache.
        result = DirectHandle_Object::new_HeapObject_DirectHandle_HeapObject(Deserializer_Isolate::ReadObject(
            this as *mut Deserializer_Isolate,
        ));
        Deserializer_Isolate::DeserializeDeferredObjects(this as *mut Deserializer_Isolate);
        Self::DeserializeEmbedderFields(
            this,
            Cast_NativeContext_c42d(result, SourceLocation::CurrentIfDebug()),
            embedder_fields_deserializer,
        );
        Self::DeserializeApiWrapperFields(this, &raw const embedder_fields_deserializer.api_wrapper_callback);
        Deserializer_Isolate::PostProcessExposedTrustedObjects(this as *mut Deserializer_Isolate);
        Deserializer_Isolate::LogNewMapEvents(this as *mut Deserializer_Isolate);
        if Deserializer_Isolate::should_rehash(this as *const Deserializer_Isolate) {
            Deserializer_Isolate::Rehash(this as *mut Deserializer_Isolate);
        }
        MaybeDirectHandle_Object::new_Object_DirectHandle_Object(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainBuffer_i8 {
    pub data_: unique_ptr_i8_array,
    pub capacity_: usize,
}

impl rt::Destroy for PlainBuffer_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainBuffer_i8) { PlainBuffer_i8::dtor(this) }
}

impl PlainBuffer_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_i8_array::new_default_delete_i8_array_0(), capacity_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_array::dtor(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn EnsureCapacity(this: *mut Self, new_capacity: usize) {
        if new_capacity > (*this).capacity_ {
            unique_ptr_i8_array::reset_i8_ptr_0(
                &raw mut (*this).data_,
                rt::operator_new(rt::array_size::<i8>(new_capacity, 0)) as *mut i8,
            );
            (*this).capacity_ = new_capacity;
        }
    }
}

impl ContextDeserializer {
    pub unsafe fn DeserializeEmbedderFields(
        this: *mut Self,
        context: DirectHandle_NativeContext,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) {
        if !SnapshotByteSource::HasMore(Deserializer_Isolate::source(this as *mut Deserializer_Isolate))
            || SnapshotByteSource::Peek(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32
                != SerializerDeserializer::kEmbedderFieldsData as i32
        {
            return;
        }
        // Consume `kEmbedderFieldsData`.
        SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate));
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(
            &raw mut no_js,
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
        );
        let _no_js = rt::guard(&raw mut no_js);
        let mut no_compile = rt::room!(DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(
            &raw mut no_compile,
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
        );
        let _no_compile = rt::guard(&raw mut no_compile);
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        let mut buffer = PlainBuffer_i8::new();
        let _buffer = rt::guard(&raw mut buffer);
        let mut code = SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32;
        while code != SerializerDeserializer::kSynchronize as i32 {
            {
                let _scope =
                    rt::scoped(HandleScope::new(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)));
                let heap_object = DirectHandle_HeapObject::new_HeapObject(Cast_HeapObject_HeapObject_Handle(
                    Deserializer_Isolate::GetBackReferencedObject(this as *mut Deserializer_Isolate),
                    SourceLocation::CurrentIfDebug(),
                ));
                let index =
                    SnapshotByteSource::GetUint30(Deserializer_Isolate::source(this as *mut Deserializer_Isolate))
                        as i32;
                let size =
                    SnapshotByteSource::GetUint30(Deserializer_Isolate::source(this as *mut Deserializer_Isolate))
                        as i32;
                PlainBuffer_i8::EnsureCapacity(&raw mut buffer, size as usize);
                SnapshotByteSource::CopyRaw(
                    Deserializer_Isolate::source(this as *mut Deserializer_Isolate),
                    PlainBuffer_i8::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                if IsJSObject_Tagged_HeapObject(heap_object.op_deref()) {
                    let obj = Cast_JSObject_HeapObject_DirectHandle(heap_object, SourceLocation::CurrentIfDebug());
                    let callback = embedder_fields_deserializer.js_object_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(obj)),
                        index,
                        StartupData { data: PlainBuffer_i8::data(&raw mut buffer), raw_size: size },
                        callback.data,
                    );
                } else {
                    let callback = embedder_fields_deserializer.context_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::ToLocal_DirectHandle_NativeContext(context)),
                        index,
                        StartupData { data: PlainBuffer_i8::data(&raw mut buffer), raw_size: size },
                        callback.data,
                    );
                }
            }
            code = SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32;
        }
    }

    pub unsafe fn DeserializeApiWrapperFields(
        this: *mut Self,
        api_wrapper_callback: *const DeserializeAPIWrapperCallback,
    ) {
        if !SnapshotByteSource::HasMore(Deserializer_Isolate::source(this as *mut Deserializer_Isolate))
            || SnapshotByteSource::Peek(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32
                != SerializerDeserializer::kApiWrapperFieldsData as i32
        {
            return;
        }
        // Consume `kApiWrapperFieldsData`.
        SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate));
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(
            &raw mut no_js,
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
        );
        let _no_js = rt::guard(&raw mut no_js);
        let mut no_compile = rt::room!(DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(
            &raw mut no_compile,
            Deserializer_Isolate::isolate(this as *const Deserializer_Isolate),
        );
        let _no_compile = rt::guard(&raw mut no_compile);
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        let mut buffer = PlainBuffer_i8::new();
        let _buffer = rt::guard(&raw mut buffer);
        // The block for `kApiWrapperFieldsData` consists of consecutive `kNewObject`
        // blocks that are in the end terminated with a `kSynchronize`.
        let mut code = SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32;
        while code != SerializerDeserializer::kSynchronize as i32 {
            {
                let _scope =
                    rt::scoped(HandleScope::new(Deserializer_Isolate::isolate(this as *const Deserializer_Isolate)));
                let js_object = DirectHandle_JSObject::new_JSObject(Cast_JSObject_HeapObject_Handle(
                    Deserializer_Isolate::GetBackReferencedObject(this as *mut Deserializer_Isolate),
                    SourceLocation::CurrentIfDebug(),
                ));
                let size =
                    SnapshotByteSource::GetUint30(Deserializer_Isolate::source(this as *mut Deserializer_Isolate))
                        as i32;
                PlainBuffer_i8::EnsureCapacity(&raw mut buffer, size as usize);
                SnapshotByteSource::CopyRaw(
                    Deserializer_Isolate::source(this as *mut Deserializer_Isolate),
                    PlainBuffer_i8::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                rt::known((*api_wrapper_callback).callback)(
                    rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(js_object)),
                    StartupData { data: PlainBuffer_i8::data(&raw mut buffer), raw_size: size },
                    (*api_wrapper_callback).data,
                );
            }
            code = SnapshotByteSource::Get(Deserializer_Isolate::source(this as *mut Deserializer_Isolate)) as i32;
        }
    }
}

// Deserializes the context-dependent object graph rooted at a given object.
// The ContextDeserializer is not expected to deserialize any code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializer {
    pub base: Deserializer_Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializer_vtable {
    pub destroy: unsafe fn(*mut ContextDeserializer),
    pub delete: unsafe fn(*mut ContextDeserializer),
    pub VisitRootPointers: unsafe fn(*mut ContextDeserializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ContextDeserializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ContextDeserializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ContextDeserializer, usize, usize),
    pub Synchronize: unsafe fn(*mut ContextDeserializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ContextDeserializer) -> GarbageCollector,
}

impl rt::Destroy for ContextDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextDeserializer) { ContextDeserializer::dtor(this) }
}

pub static ContextDeserializer_VTABLE: rt::Const<(rt::VTable<ContextDeserializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextDeserializer_vtable {
            destroy: ContextDeserializer::dtor,
            delete: |p0| unsafe {
                ContextDeserializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer_Isolate::VisitRootPointers(
                    p0 as *mut Deserializer_Isolate,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::VisitCompressedRootPointers(
                    p0 as *mut RootVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { Deserializer_Isolate::Synchronize(p0 as *mut Deserializer_Isolate, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ContextDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Deserializer_Isolate::dtor(this as *mut Deserializer_Isolate); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const SnapshotData, can_rehash: bool) {
        Deserializer_Isolate::ctor(
            this as *mut Deserializer_Isolate,
            isolate,
            SnapshotData::UntrustedPayload(data),
            SnapshotData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            false,
            can_rehash,
            deserializer_isolate_snapshot_trust_level::kTrusted,
        );
        *(this as *mut *const rt::Table) = &raw const ContextDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }
}
