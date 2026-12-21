// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-deserializer.cc, src/snapshot/context-deserializer.h

use std::ptr;
use crate::include::v8_snapshot::{DeserializeAPIWrapperCallback, StartupData};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray};
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::common::assert_scope::{DisallowCompilation, DisallowJavascriptExecution};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_object::{HeapObject, is_js_object_heap_object};
use crate::src::objects::js_objects::{JSGlobalProxy, JSObject};
use crate::src::objects::objects::Object;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::snapshot::deserializer::{Deserializer, SnapshotTrustLevel};
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializerDeserializer};
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_embedder_data_array, src::objects::heap_object::is_native_context};

/// Deserializes the context-dependent object graph rooted at a given object.
/// The ContextDeserializer is not expected to deserialize any code objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextDeserializer {
    pub base: Deserializer<Isolate>,
}

rt::derives!(ContextDeserializer, base: Deserializer<Isolate>);

impl ContextDeserializer {
    #[inline]
    pub unsafe fn destroy(&self) { Deserializer::<Isolate>::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, data: Ptr<SnapshotData>, can_rehash: bool) {
        Deserializer::<Isolate>::construct(
            self,
            isolate,
            data.untrusted_payload(),
            data.trusted_payload(),
            data.get_magic_number(),
            /* deserializing_user_code */ false,
            can_rehash,
            SnapshotTrustLevel::Trusted,
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTEXT_DESERIALIZER_VTABLE));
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
    unsafe fn destroy(this: *mut ContextDeserializer) { ContextDeserializer::destroy(&*this) }
}

pub static CONTEXT_DESERIALIZER_VTABLE: rt::Const<(rt::VTable<ContextDeserializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextDeserializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).visit_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut RootVisitor).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Deserializer<Isolate>).synchronize(SyncTag::from_raw(p1))
            },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl ContextDeserializer {
    pub unsafe fn deserialize_context(
        isolate: Ptr<Isolate>,
        data: Ptr<SnapshotData>,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC23.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC23.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".p(),
                h,
            );
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        rt::object!(
            histogram_timer =
                NestedTimedHistogramScope::construct(isolate.counters().snapshot_deserialize_context(), Ptr::null())
        );
        rt::object!(d = Self::construct(isolate, data, can_rehash));
        let maybe_result = d.deserialize(isolate, global_proxy, embedder_fields_deserializer);
        if V8_FLAGS.profile_deserialization.to_value() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = data.raw_data().size() as i32;
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Deserializing context #%zu (%d bytes) took %0.3f ms]\n".p(), rt::va!(context_index, bytes, ms));
        }
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !maybe_result.to_handle_direct_handle_ptr(result.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<Context, Object, _, DirectHandle<Context>>(result))
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC23: rt::Global<isize> = rt::Global::new(0);

impl ContextDeserializer {
    /// Deserialize a single object and the objects reachable from it.
    pub unsafe fn deserialize(
        &self,
        isolate: Ptr<Isolate>,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Object> {
        // Replace serialized references to the global proxy and its map with the
        // given global proxy and its map.
        self.add_attached_object(DirectHandle::from_direct_handle_js_global_proxy(global_proxy));
        self.add_attached_object(DirectHandle::from_direct_handle_map(direct_handle_tagged(
            global_proxy.map(),
            isolate,
        )));
        // There's no code deserialized here. If this assert fires then that's
        // changed and logging should be added to notify the profiler et al. of
        // the new code, which also has to be flushed from instruction cache.
        let result: DirectHandle<Object, Handle<Object>>;
        {
            // Each function of the context gets an entry in the JSDispatchTable. To
            // make the table writable and read-only again for each of them would take
            // a sixth of the time. No JavaScript runs in here.
            let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"Dispatch entries of a context".p()));
            result = DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_object(self.read_object());
            rt::dcheck!(is_native_context(result.deref_object()));
            self.deserialize_deferred_objects();
        }
        self.deserialize_embedder_fields(cast::<NativeContext, Object, _, _>(result), embedder_fields_deserializer);
        self.deserialize_api_wrapper_fields(embedder_fields_deserializer.api_wrapper_callback.p());
        self.post_process_exposed_trusted_objects();
        self.log_new_map_events();
        if self.should_rehash() {
            self.rehash();
        }
        MaybeDirectHandle::from_direct_handle_2(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlainBuffer {
    pub data: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    pub capacity: usize,
}

impl PlainBuffer {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: UniquePtrArray::new(), capacity: 0 } }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<i8> { self.data.get() }

    #[inline]
    pub unsafe fn ensure_capacity(&self, new_capacity: usize) {
        if new_capacity > self.capacity {
            self.data.reset_with_ptr(rt::operator_new_array(rt::array_size::<i8>(new_capacity, 0)).cast());
            self.m().capacity = new_capacity;
        }
    }
}

impl rt::Destroy for PlainBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut PlainBuffer) { PlainBuffer::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
impl ContextDeserializer {
    pub unsafe fn deserialize_embedder_fields(
        &self,
        context: DirectHandle<NativeContext>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) {
        if !self.source().has_more() || self.source().peek() != SerializerDeserializer::EMBEDDER_FIELDS_DATA {
            return;
        }
        // Consume `EMBEDDER_FIELDS_DATA`.
        self.source().get();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(self.isolate()));
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        let mut code = self.source().get() as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(self.isolate()));
                let heap_object =
                    <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(
                        self.get_back_referenced_object(),
                    ));
                let index = self.source().get_uint30() as i32;
                let size = self.source().get_uint30() as i32;
                buffer.ensure_capacity(size as usize);
                self.source().copy_raw(buffer.data().cast(), size as usize);
                if is_js_object_heap_object(heap_object.deref_heap_object()) {
                    let obj = cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(heap_object);
                    let callback = embedder_fields_deserializer.js_object_callback;
                    rt::dcheck!(callback.callback.is_some());
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_js_object(obj)),
                        index,
                        StartupData { data: buffer.data(), raw_size: size },
                        callback.data.raw(),
                    );
                } else {
                    rt::dcheck!(is_embedder_data_array(heap_object.deref_heap_object()));
                    let callback = embedder_fields_deserializer.context_callback;
                    rt::dcheck!(callback.callback.is_some());
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_native_context(context)),
                        index,
                        StartupData { data: buffer.data(), raw_size: size },
                        callback.data.raw(),
                    );
                }
            }
            code = self.source().get() as i32;
        }
    }

    pub unsafe fn deserialize_api_wrapper_fields(&self, api_wrapper_callback: Ptr<DeserializeAPIWrapperCallback>) {
        if !self.source().has_more() || self.source().peek() != SerializerDeserializer::API_WRAPPER_FIELDS_DATA {
            return;
        }
        // Consume `API_WRAPPER_FIELDS_DATA`.
        self.source().get();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(self.isolate()));
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        // The block for `API_WRAPPER_FIELDS_DATA` consists of consecutive `kNewObject`
        // blocks that are in the end terminated with a `SYNCHRONIZE`.
        let mut code = self.source().get() as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(self.isolate()));
                let js_object =
                    <DirectHandle<JSObject>>::from_handle(cast::<JSObject, HeapObject, _, Handle_2<JSObject>>(
                        self.get_back_referenced_object(),
                    ));
                let size = self.source().get_uint30() as i32;
                buffer.ensure_capacity(size as usize);
                self.source().copy_raw(buffer.data().cast(), size as usize);
                rt::dcheck!(api_wrapper_callback.callback.is_some());
                rt::known(api_wrapper_callback.callback)(
                    rt::same_bytes(Utils::to_local_js_object(js_object)),
                    StartupData { data: buffer.data(), raw_size: size },
                    api_wrapper_callback.data.raw(),
                );
            }
            code = self.source().get() as i32;
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/context_deserializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
