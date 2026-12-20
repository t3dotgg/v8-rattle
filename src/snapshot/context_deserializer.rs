// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-deserializer.cc, src/snapshot/context-deserializer.h

use crate::include::v8_snapshot::{DeserializeAPIWrapperCallback, StartupData};
use crate::lib::memory::UniquePtrArray_2;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::common::assert_scope::{DisallowCompilation, DisallowJavascriptExecution};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{HeapObject, is_js_object_heap_object};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializerDeserializer};
use crate::src::snapshot::snapshot_data::{SerializedData, SnapshotData};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSource;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::utils::print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

/// Deserializes the context-dependent object graph rooted at a given object.
/// The ContextDeserializer is not expected to deserialize any code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializer {
    pub base: Deserializer<Isolate>,
}

impl ContextDeserializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Deserializer::<Isolate>::destroy(this as *mut Deserializer<Isolate>); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, data: *const SnapshotData, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            this as *mut Deserializer<Isolate>,
            isolate,
            SnapshotData::untrusted_payload(data),
            SnapshotData::trusted_payload(data),
            SerializedData::get_magic_number(data as *const SerializedData),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *(this as *mut *const rt::Table) = rt::table!(CONTEXT_DESERIALIZER_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializerVtable {
    pub destroy: unsafe fn(*mut ContextDeserializer),
    pub delete: unsafe fn(*mut ContextDeserializer),
    pub visit_root_pointers: unsafe fn(*mut ContextDeserializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ContextDeserializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ContextDeserializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ContextDeserializer, usize, usize),
    pub synchronize: unsafe fn(*mut ContextDeserializer, u32),
    pub collector: unsafe fn(*const ContextDeserializer) -> i32,
}

impl rt::Destroy for ContextDeserializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextDeserializer) { ContextDeserializer::destroy(this) }
}

pub static CONTEXT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ContextDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextDeserializerVtable {
            destroy: ContextDeserializer::destroy,
            delete: |p0| unsafe {
                ContextDeserializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Deserializer::<Isolate>::visit_root_pointers::<V8FileLogger>(
                    p0 as *mut Deserializer<Isolate>,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                RootVisitor::visit_compressed_root_pointers(
                    p0 as *mut RootVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Deserializer::<Isolate>::synchronize(p0 as *mut Deserializer<Isolate>, SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl ContextDeserializer {
    pub unsafe fn deserialize_context(
        isolate: *mut Isolate,
        data: *const SnapshotData,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC22.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC22.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::snapshot_deserialize_context(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>()
            )
        );
        rt::object!(d = Self::construct(isolate, data, can_rehash));
        let maybe_result = Self::deserialize(d, isolate, global_proxy, embedder_fields_deserializer);
        if V8_FLAGS.profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotData::raw_data(data).size() as i32;
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(
                c"[Deserializing context #%zu (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(context_index, bytes, ms),
            );
        }
        let mut result = DirectHandle::<Object>::new();
        if !maybe_result.to_handle(&raw mut result) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<Context>, Context, Object>(
            result,
        ))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC22: rt::Global<isize> = rt::Global::new(0);

impl ContextDeserializer {
    /// Deserialize a single object and the objects reachable from it.
    pub unsafe fn deserialize(
        this: *mut Self,
        isolate: *mut Isolate,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Object> {
        // Replace serialized references to the global proxy and its map with the
        // given global proxy and its map.
        Deserializer::<Isolate>::add_attached_object(
            this as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::from_direct_handle_js_global_proxy(global_proxy),
        );
        Deserializer::<Isolate>::add_attached_object(
            this as *mut Deserializer<Isolate>,
            DirectHandle::<HeapObject>::from_direct_handle_map(direct_handle_tagged::<Tagged<Map>, Map>(
                HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject),
                isolate,
            )),
        );
        // There's no code deserialized here. If this assert fires then that's
        // changed and logging should be added to notify the profiler et al. of
        // the new code, which also has to be flushed from instruction cache.
        let result =
            DirectHandle::<Object>::from_direct_handle_heap_object(
                Deserializer::<Isolate>::read_object::<V8FileLogger>(this as *mut Deserializer<Isolate>),
            );
        Deserializer::<Isolate>::deserialize_deferred_objects(this as *mut Deserializer<Isolate>);
        Self::deserialize_embedder_fields(
            this,
            cast::<DirectHandle<Object>, DirectHandle<NativeContext>, NativeContext, Object>(result),
            embedder_fields_deserializer,
        );
        Self::deserialize_api_wrapper_fields(this, &raw const embedder_fields_deserializer.api_wrapper_callback);
        Deserializer::<Isolate>::post_process_exposed_trusted_objects(this as *mut Deserializer<Isolate>);
        Deserializer::<Isolate>::log_new_map_events::<V8FileLogger>(this as *mut Deserializer<Isolate>);
        if Deserializer::<Isolate>::should_rehash(this as *const Deserializer<Isolate>) {
            Deserializer::<Isolate>::rehash(this as *mut Deserializer<Isolate>);
        }
        MaybeDirectHandle::from_direct_handle(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainBuffer {
    pub data: UniquePtrArray_2<[i8; 0], *mut i8>,
    pub capacity: usize,
}

impl PlainBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: UniquePtrArray_2::<[i8; 0], *mut i8>::new(), capacity: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray_2::<[i8; 0], *mut i8>::destroy(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { (*this).data.get() }

    #[inline]
    pub unsafe fn ensure_capacity(this: *mut Self, new_capacity: usize) {
        if new_capacity > (*this).capacity {
            UniquePtrArray_2::<[i8; 0], *mut i8>::reset_with_ptr(
                &raw mut (*this).data,
                rt::operator_new_array(rt::array_size::<i8>(new_capacity, 0)) as *mut i8,
            );
            (*this).capacity = new_capacity;
        }
    }
}

impl rt::Destroy for PlainBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainBuffer) { PlainBuffer::destroy(this) }
}

impl ContextDeserializer {
    pub unsafe fn deserialize_embedder_fields(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) {
        if !SnapshotByteSource::has_more(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
            || SnapshotByteSource::peek(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                != SerializerDeserializer::EMBEDDER_FIELDS_DATA
        {
            return;
        }
        // Consume `EMBEDDER_FIELDS_DATA`.
        SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
        rt::object!(
            no_js = DisallowJavascriptExecution::construct_with_isolate(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            ))
        );
        rt::object!(
            no_compile = DisallowCompilation::construct_with_isolate(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            ))
        );
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        let mut code =
            SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
                let heap_object = DirectHandle::<HeapObject>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<HeapObject>,
                    HeapObject,
                    HeapObject,
                >(
                    Deserializer::<Isolate>::get_back_referenced_object(this as *mut Deserializer<Isolate>),
                ));
                let index =
                    SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                let size =
                    SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                PlainBuffer::ensure_capacity(&raw mut buffer, size as usize);
                SnapshotByteSource::copy_raw(
                    Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
                    PlainBuffer::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                if is_js_object_heap_object(heap_object.deref_heap_object()) {
                    let obj =
                        cast::<DirectHandle<HeapObject>, DirectHandle<JSObject>, JSObject, HeapObject>(heap_object);
                    let callback = embedder_fields_deserializer.js_object_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_js_object(obj)),
                        index,
                        StartupData { data: PlainBuffer::data(&raw mut buffer), raw_size: size },
                        callback.data,
                    );
                } else {
                    let callback = embedder_fields_deserializer.context_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_native_context(context)),
                        index,
                        StartupData { data: PlainBuffer::data(&raw mut buffer), raw_size: size },
                        callback.data,
                    );
                }
            }
            code = SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        }
    }

    pub unsafe fn deserialize_api_wrapper_fields(
        this: *mut Self,
        api_wrapper_callback: *const DeserializeAPIWrapperCallback,
    ) {
        if !SnapshotByteSource::has_more(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
            || SnapshotByteSource::peek(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                != SerializerDeserializer::API_WRAPPER_FIELDS_DATA
        {
            return;
        }
        // Consume `API_WRAPPER_FIELDS_DATA`.
        SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>));
        rt::object!(
            no_js = DisallowJavascriptExecution::construct_with_isolate(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            ))
        );
        rt::object!(
            no_compile = DisallowCompilation::construct_with_isolate(Deserializer::<Isolate>::isolate(
                this as *const Deserializer<Isolate>
            ))
        );
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        // The block for `API_WRAPPER_FIELDS_DATA` consists of consecutive `kNewObject`
        // blocks that are in the end terminated with a `SYNCHRONIZE`.
        let mut code =
            SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(Deserializer::<Isolate>::isolate(
                    this as *const Deserializer<Isolate>,
                )));
                let js_object = DirectHandle::<JSObject>::from_handle(cast::<
                    Handle<HeapObject>,
                    Handle<JSObject>,
                    JSObject,
                    HeapObject,
                >(
                    Deserializer::<Isolate>::get_back_referenced_object(this as *mut Deserializer<Isolate>),
                ));
                let size =
                    SnapshotByteSource::get_uint30(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>))
                        as i32;
                PlainBuffer::ensure_capacity(&raw mut buffer, size as usize);
                SnapshotByteSource::copy_raw(
                    Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>),
                    PlainBuffer::data(&raw mut buffer) as *mut rt::c_void,
                    size as usize,
                );
                rt::known((*api_wrapper_callback).callback)(
                    rt::same_bytes(Utils::to_local_js_object(js_object)),
                    StartupData { data: PlainBuffer::data(&raw mut buffer), raw_size: size },
                    (*api_wrapper_callback).data,
                );
            }
            code = SnapshotByteSource::get(Deserializer::<Isolate>::source(this as *mut Deserializer<Isolate>)) as i32;
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/context_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
