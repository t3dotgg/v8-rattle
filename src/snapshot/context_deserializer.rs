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
use crate::src::handles::handles::{DirectHandle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{HeapObject, IsJSObject_Tagged_HeapObject};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, deserializer_snapshot_trust_level};
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializerDeserializer};
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::utils::PrintF;

impl ContextDeserializer {
    pub unsafe fn DeserializeContext(
        isolate: *mut Isolate,
        data: *const SnapshotData,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        let mut trace_event_unique_category_group_enabled22 =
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
        rt::local!(histogram_timer, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            histogram_timer,
            Counters::snapshot_deserialize_context(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(histogram_timer);
        rt::local!(d, Self);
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
        let mut result = DirectHandle::<Object>::new();
        if !maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            return MaybeDirectHandle::<Context>::new();
        }
        MaybeDirectHandle::<Context>::new_T_259::<Context>(internal_Cast_T_SourceLocation_520_cef79::<Object, Context>(
            result,
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

pub static ContextDeserializer_DeserializeContext_trace_event_unique_atomic22: rt::Global<isize> = rt::Global::new(0);

impl ContextDeserializer {
    /// Deserialize a single object and the objects reachable from it.
    pub unsafe fn Deserialize(
        this: *mut Self,
        isolate: *mut Isolate,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Object> {
        // Replace serialized references to the global proxy and its map with the
        // given global proxy and its map.
        Deserializer::<Isolate>::AddAttachedObject(
            this as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::new_T_669::<JSGlobalProxy>(global_proxy),
        );
        Deserializer::<Isolate>::AddAttachedObject(
            this as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::new_T_669::<Map>(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(global_proxy.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                isolate,
            )),
        );
        // There's no code deserialized here. If this assert fires then that's
        // changed and logging should be added to notify the profiler et al. of
        // the new code, which also has to be flushed from instruction cache.
        let result = DirectHandle::<Object>::new_T_669::<HeapObject>(
            Deserializer::<Isolate>::internal_ReadObject_c7ca2(this as *mut Deserializer<Isolate>),
        );
        Deserializer::<Isolate>::internal_DeserializeDeferredObjects_4284c(this as *mut Deserializer<Isolate>);
        Self::DeserializeEmbedderFields(
            this,
            internal_Cast_T_SourceLocation_520_cef79::<Object, NativeContext>(result, SourceLocation::CurrentIfDebug()),
            embedder_fields_deserializer,
        );
        Self::DeserializeApiWrapperFields(this, &raw const embedder_fields_deserializer.api_wrapper_callback);
        Deserializer::<Isolate>::internal_PostProcessExposedTrustedObjects_ab96b(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::internal_LogNewMapEvents_2ca80(this as *mut Deserializer<Isolate>);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            Deserializer::<Isolate>::internal_Rehash_dc94b(this as *mut Deserializer<Isolate>);
        }
        MaybeDirectHandle::<Object>::new_T_259::<Object>(result)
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
    pub unsafe fn new() -> Self { Self { data_: unique_ptr_i8_array::__Cr_new_435_2f58f(), capacity_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).data_.get() }

    #[inline]
    pub unsafe fn EnsureCapacity(this: *mut Self, new_capacity: usize) {
        if new_capacity > (*this).capacity_ {
            unique_ptr_i8_array::__Cr_reset_T_558_78df3(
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
        context: DirectHandle<NativeContext>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) {
        if !SnapshotByteSource::HasMore(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
            || SnapshotByteSource::Peek(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                != SerializerDeserializer::kEmbedderFieldsData
        {
            return;
        }
        // Consume `kEmbedderFieldsData`.
        SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(
            no_js,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
        );
        let _no_js = rt::guard(no_js);
        rt::local!(no_compile, DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(
            no_compile,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
        );
        let _no_compile = rt::guard(no_compile);
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        let mut buffer = PlainBuffer_i8::new();
        let _buffer = rt::guard(&raw mut buffer);
        let mut code =
            SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        while code != SerializerDeserializer::kSynchronize as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
                let heap_object =
                    DirectHandle::<HeapObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        HeapObject,
                        HeapObject,
                    >(
                        Deserializer::<Isolate>::GetBackReferencedObject(this as *mut Deserializer<Isolate>),
                        SourceLocation::CurrentIfDebug(),
                    ));
                let index =
                    SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                let size =
                    SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                PlainBuffer_i8::EnsureCapacity(&raw mut buffer, size as usize);
                SnapshotByteSource::CopyRaw(
                    Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
                    PlainBuffer_i8::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                if IsJSObject_Tagged_HeapObject(heap_object.internal_op_deref_const_e170f()) {
                    let obj = internal_Cast_T_SourceLocation_520_cef79::<HeapObject, JSObject>(
                        heap_object,
                        SourceLocation::CurrentIfDebug(),
                    );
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
            code = SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        }
    }

    pub unsafe fn DeserializeApiWrapperFields(
        this: *mut Self,
        api_wrapper_callback: *const DeserializeAPIWrapperCallback,
    ) {
        if !SnapshotByteSource::HasMore(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
            || SnapshotByteSource::Peek(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                != SerializerDeserializer::kApiWrapperFieldsData
        {
            return;
        }
        // Consume `kApiWrapperFieldsData`.
        SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(
            no_js,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
        );
        let _no_js = rt::guard(no_js);
        rt::local!(no_compile, DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(
            no_compile,
            Deserializer::<Isolate>::isolate(this as *const Deserializer<Isolate>),
        );
        let _no_compile = rt::guard(no_compile);
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        let mut buffer = PlainBuffer_i8::new();
        let _buffer = rt::guard(&raw mut buffer);
        // The block for `kApiWrapperFieldsData` consists of consecutive `kNewObject`
        // blocks that are in the end terminated with a `kSynchronize`.
        let mut code =
            SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        while code != SerializerDeserializer::kSynchronize as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
                let js_object =
                    DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                        HeapObject,
                        JSObject,
                    >(
                        Deserializer::<Isolate>::GetBackReferencedObject(this as *mut Deserializer<Isolate>),
                        SourceLocation::CurrentIfDebug(),
                    ));
                let size =
                    SnapshotByteSource::GetUint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                PlainBuffer_i8::EnsureCapacity(&raw mut buffer, size as usize);
                SnapshotByteSource::CopyRaw(
                    Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
                    PlainBuffer_i8::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                rt::known((*api_wrapper_callback).callback)(
                    rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(js_object)),
                    StartupData { data: PlainBuffer_i8::data(&raw mut buffer), raw_size: size },
                    (*api_wrapper_callback).data,
                );
            }
            code = SnapshotByteSource::Get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        }
    }
}

/// Deserializes the context-dependent object graph rooted at a given object.
/// The ContextDeserializer is not expected to deserialize any code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializer {
    pub base: Deserializer<Isolate>,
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
                Deserializer::<Isolate>::internal_VisitRootPointers_Root_i8_ptr_FullObjectSlot_FullObjectSlot_2479d(
                    p0 as *mut Deserializer<Isolate>,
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
            Synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::internal_Synchronize_SyncTag_70fcf(p0 as *mut Deserializer<Isolate>, p1)
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
        },
    },));

impl ContextDeserializer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Deserializer::<Isolate>::internal_dtor_3c613(this as *mut Deserializer<Isolate>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, data: *const SnapshotData, can_rehash: bool) {
        Deserializer::<Isolate>::ctor(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::UntrustedPayload(data),
            SnapshotData::TrustedPayload(data),
            SerializedData::GetMagicNumber(data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            deserializer_snapshot_trust_level::kTrusted,
        );
        *(this as *mut *const rt::Table) = &raw const ContextDeserializer_VTABLE.0.0.slots as *const rt::Table;
    }
}
