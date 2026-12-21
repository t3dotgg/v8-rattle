// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-serializer.cc, src/snapshot/context-serializer.h

use std::ptr;
use crate::include::v8_context;
use crate::include::v8_internal::{ExternalPointerTag, NULL_ADDRESS};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_sandbox::ANY_CPP_HEAP_POINTER;
use crate::include::v8_snapshot::{SerializeContextDataCallback, SerializeInternalFieldsCallback, StartupData};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, optional_2};
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_gt;
use crate::src::common::assert_scope::{DisallowCompilation, DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::instance_type;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::embedder_data_slot::{EmbedderDataSlot, New};
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_info_heap_object, is_class_positions_heap_object, is_code_heap_object,
    is_heap_number_heap_object, is_instruction_stream, is_interceptor_info, is_js_api_wrapper_object,
    is_name_heap_object, is_scope_info_heap_object, is_script_heap_object, is_shared_function_info_heap_object,
    is_template_info_heap_object,
};
use crate::src::objects::instance_type::{is_embedder_data_array, is_feedback_vector, is_js_function, is_js_object};
use crate::src::objects::js_function::{BudgetModification, JSFunction};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializeEmbedderFieldsCallback, SerializerDeserializer, SerializerDeserializerSlotType,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::startup_serializer::StartupSerializer;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_internalized_string_heap_object,
    src::objects::heap_object::is_native_context_heap_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSerializer {
    pub base: Serializer,
    pub startup_serializer: Ptr<StartupSerializer>,
    pub serialize_embedder_fields: SerializeEmbedderFieldsCallback,
    /// Indicates whether we only serialized hash tables that we can rehash.
    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub can_be_rehashed: bool,
    pub context: Tagged<Context>,
    /// Used to store serialized data for embedder fields.
    pub embedder_fields_sink: SnapshotByteSink,
    /// Used to store serialized data for API wrappers.
    pub api_wrapper_sink: SnapshotByteSink,
}

rt::derives!(ContextSerializer, base: Serializer);

impl ContextSerializer {
    #[inline]
    pub unsafe fn can_be_rehashed(&self) -> bool { self.can_be_rehashed }

    #[inline]
    pub unsafe fn serialize_read_only_pointers_as_raw_data(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSerializerVtable {
    pub destroy: unsafe fn(*mut ContextSerializer),
    pub delete: unsafe fn(*mut ContextSerializer),
    pub visit_root_pointers: unsafe fn(*mut ContextSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ContextSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ContextSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ContextSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut ContextSerializer, u32),
    pub collector: unsafe fn(*const ContextSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut ContextSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut ContextSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut ContextSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const ContextSerializer) -> bool,
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const ContextSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut ContextSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut ContextSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ContextSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSerializer) { ContextSerializer::destroy(&*this) }
}

pub static CONTEXT_SERIALIZER_VTABLE: rt::Const<(rt::VTable<ContextSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextSerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Serializer).visit_root_pointers(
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
            synchronize: |p0, p1| unsafe { Ptr::new(p0 as *mut RootVisitor).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { Ptr::new(p0 as *mut RootVisitor).collector() as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_deferred_object(rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                (*p0).serialize_object_impl(rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
            },
            must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_sliced_strings_as_sequential_strings()
            },
            serialize_read_only_pointers_as_raw_data: |p0| unsafe { (*p0).serialize_read_only_pointers_as_raw_data() },
            trusted_serializer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Serializer).trusted_serializer_mut();
                p_.raw()
            },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Serializer).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
            },
        },
    },));

impl ContextSerializer {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        flags: Flags<u32, u32, u32>,
        startup_serializer: Ptr<StartupSerializer>,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        Serializer::construct(self, isolate, flags);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTEXT_SERIALIZER_VTABLE));
        self.m().startup_serializer = startup_serializer;
        self.m().serialize_embedder_fields = callback;
        self.m().can_be_rehashed = true;
        self.m().context = <Tagged<Context>>::new();
        self.m().embedder_fields_sink = SnapshotByteSink::new();
        self.m().api_wrapper_sink = SnapshotByteSink::new();
        self.initialize_code_address_map();
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTEXT_SERIALIZER_VTABLE));
        self.output_statistics(c"ContextSerializer".p());
        self.api_wrapper_sink.destroy();
        self.embedder_fields_sink.destroy();
        Serializer::destroy(self);
    }

    /// Serialize the objects reachable from a single object pointer.
    pub unsafe fn serialize(&self, o: Ptr<Tagged<Context>>, no_gc: Ptr<DisallowGarbageCollection>) {
        self.m().context = *o;
        rt::dcheck!(is_native_context_heap_object(self.context.base));
        // Upon deserialization, references to the global proxy and its map will be
        // replaced.
        self.reference_map().add_attached_reference(self.context.global_proxy().base);
        self.reference_map().add_attached_reference(self.context.global_proxy().map().base);
        // DCHECK(!IsUndefined(context->global_object()));
        // Reset math random cache to get fresh random numbers.
        MathRandom::reset_context(self.context);
        self.visit_root_pointer(Root::StartupObjectCache, Ptr::null(), FullObjectSlot::with_object(o.base.base.p()));
        self.serialize_deferred_objects();
        // Add section for embedder-serialized embedder fields.
        if !self.embedder_fields_sink.data().empty() {
            self.sink.put(SerializerDeserializer::EMBEDDER_FIELDS_DATA, c"embedder fields data".p());
            self.sink.append(self.embedder_fields_sink.p());
            self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"Finished with embedder fields data".p());
        }
        // Add section for embedder-serializer API wrappers.
        if !self.api_wrapper_sink.data().empty() {
            self.sink.put(SerializerDeserializer::API_WRAPPER_FIELDS_DATA, c"api wrapper fields data".p());
            self.sink.append(self.api_wrapper_sink.p());
            self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"Finished with api wrapper fields data".p());
        }
        self.optimize_back_references();
        self.pad(0);
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn internal_field_serialize_wrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeInternalFieldsCallback,
    api_obj: Local<Object>,
) -> StartupData {
    // If no serializer is provided and the field was empty, we
    // serialize it by default to nullptr.
    if user_callback.callback.is_none() && field_is_nullptr {
        return StartupData { data: Ptr::null(), raw_size: 0 };
    }
    rt::dcheck!(user_callback.callback.is_some());
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data.raw())
}

pub unsafe fn internal_field_serialize_wrapper_plain(
    p0: i32,
    p1: bool,
    p2: SerializeInternalFieldsCallback,
    p3: usize,
) -> StartupData {
    internal_field_serialize_wrapper(p0, p1, p2, rt::same_bytes(p3))
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn context_data_serialize_wrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeContextDataCallback,
    api_obj: Local<v8_context::Context>,
) -> StartupData {
    // For compatibility, we do not require all non-null context pointer
    // fields to be serialized by a proper user callback. Instead, if no
    // user callback is provided, we serialize it verbatim, which was
    // the old behavior before we introduce context data callbacks.
    if user_callback.callback.is_none() {
        return StartupData { data: Ptr::null(), raw_size: 0 };
    }
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data.raw())
}

pub unsafe fn context_data_serialize_wrapper_plain(
    p0: i32,
    p1: bool,
    p2: SerializeContextDataCallback,
    p3: usize,
) -> StartupData {
    context_data_serialize_wrapper(p0, p1, p2, rt::same_bytes(p3))
}

impl ContextSerializer {
    pub unsafe fn serialize_object_impl(&self, obj: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        rt::dcheck!(!Serializer::object_is_bytecode_handler(self, obj.deref_heap_object())); // Only referenced in dispatch table.
        if !self.allow_active_isolate_for_testing() {
            // When serializing a snapshot intended for real use, we should not end up
            // at another native context.
            // But in test scenarios there is no way to avoid this. Since we only
            // serialize a single context in these cases, and this context does not
            // have to be executable, we can simply ignore this.
            // DCHECK_IMPLIES(IsNativeContext(*obj), *obj == context);
        }
        let raw = obj.deref_heap_object();
        if self.serialize_root(raw) {
            return;
        }
        if self.serialize_read_only_object_reference(raw, self.sink.p()) {
            return;
        }
        if self.serialize_back_reference(raw) {
            return;
        }
        if self.startup_serializer.serialize_using_shared_heap_object_cache(self.sink.p(), obj) {
            return;
        }
        if self.should_be_in_the_startup_object_cache(obj.deref_heap_object()) {
            self.startup_serializer.serialize_using_startup_object_cache(self.sink.p(), obj);
            return;
        }
        // Pointers from the context snapshot to the objects in the startup snapshot
        // should go through the root array or through the startup object cache.
        // If this is not the case you may have to add something to the root array.
        // DCHECK(!startup_serializer->reference_map_contains(obj));
        // All the internalized strings that the context snapshot needs should be
        // either in the root table or in the shared heap object cache.
        rt::dcheck!(!is_internalized_string_heap_object(obj.deref_heap_object()));
        // Function and object templates are not context specific.
        rt::dcheck!(!is_template_info_heap_object(obj.deref_heap_object()));
        let instance_type = obj.map().instance_type();
        if is_feedback_vector(instance_type) {
            // Clear literal boilerplates and feedback.
            cast::<FeedbackVector, HeapObject, _, Handle_2<FeedbackVector>>(obj).clear_slots(self.isolate());
        } else if is_js_object(instance_type) {
            let js_obj = cast::<JSObject, HeapObject, _, Handle_2<JSObject>>(obj);
            let embedder_fields_count = js_obj.get_embedder_field_count();
            if embedder_fields_count > 0 {
                rt::dcheck!(!HeapObject::needs_rehashing(&js_obj));
                let api_obj = Utils::to_local::<JSObject, _, Object>(js_obj);
                let user_callback = self.serialize_embedder_fields.js_object_callback;
                self.serialize_object_with_embedder_fields(
                    js_obj,
                    embedder_fields_count,
                    Some(internal_field_serialize_wrapper_plain),
                    user_callback,
                    api_obj,
                );
                if is_js_api_wrapper_object(js_obj.deref().base) {
                    self.serialize_api_wrapper_fields(DirectHandle::from_handle(js_obj));
                }
                return;
            }
            if is_js_function(instance_type) {
                // Unconditionally reset the JSFunction to its SFI's code, since we can't
                // serialize optimized code anyway.
                let closure = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj.deref_heap_object());
                if closure.shared().has_bytecode_array() {
                    closure.set_interrupt_budget(self.isolate(), BudgetModification::Reset, optional_2::new());
                }
                closure.reset_if_code_flushed(
                    self.isolate(),
                    Ptr::to(&mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0),
                );
                if closure.is_compiled(IsolateForSandbox::from_isolate(self.isolate())) {
                    if closure.shared().has_baseline_code() {
                        closure.shared().flush_baseline_code();
                    }
                    let sfi_code = closure.shared().get_code(self.isolate());
                    if !sfi_code
                        .base
                        .base
                        .safe_equals(closure.code(IsolateForSandbox::from_isolate(self.isolate())).base.base)
                    {
                        closure.update_code(self.isolate(), sfi_code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                }
            }
        } else if is_embedder_data_array(instance_type) && !self.allow_active_isolate_for_testing() {
            // DCHECK_EQ(*obj, context->embedder_data());
            let embedder_data = cast::<EmbedderDataArray, HeapObject, _, Handle_2<EmbedderDataArray>>(obj);
            let embedder_fields_count = embedder_data.length();
            if embedder_data.length() > 0 {
                let context_handle = <DirectHandle<Context>>::with_object(self.context, self.isolate());
                let api_obj = Utils::to_local_native_context(cast::<NativeContext, Context, _, _>(context_handle));
                let user_callback = self.serialize_embedder_fields.context_callback;
                self.serialize_object_with_embedder_fields(
                    embedder_data,
                    embedder_fields_count,
                    Some(context_data_serialize_wrapper_plain),
                    user_callback,
                    api_obj,
                );
                return;
            }
        }
        self.check_rehashability(obj.deref_heap_object());
        // Object has not yet been serialized.  Serialize it here.
        rt::scoped!(
            SerializerObjectSerializer,
            serializer = SerializerObjectSerializer::new(self.p().cast(), obj, self.sink.p())
        );
        serializer.serialize(slot_type);
        if instance_type::is_js_api_wrapper_object(instance_type) {
            self.serialize_api_wrapper_fields(DirectHandle::from_handle(cast::<
                JSObject,
                HeapObject,
                _,
                Handle_2<JSObject>,
            >(obj)));
        }
    }

    pub unsafe fn should_be_in_the_startup_object_cache(&self, o: TaggedHeapObject) -> bool {
        // We can't allow scripts to be part of the context snapshot because they
        // contain a unique ID, and deserializing several context snapshots containing
        // script would cause dupes.
        is_name_heap_object(o)
            || is_script_heap_object(o)
            || is_shared_function_info_heap_object(o)
            || is_heap_number_heap_object(o)
            || is_code_heap_object(o)
            || is_instruction_stream(o)
            || is_scope_info_heap_object(o)
            || is_accessor_info_heap_object(o)
            || is_interceptor_info(o)
            || is_template_info_heap_object(o)
            || is_class_positions_heap_object(o)
            || o.map().base.base.eq(ReadOnlyRoots::from_isolate(self.isolate()).fixed_cow_array_map().base.base.base)
    }
}

pub unsafe fn data_is_empty(data: StartupData) -> bool { data.raw_size == 0 }

impl ContextSerializer {
    #[cfg(not(feature = "libv8.so"))]
    /// For JS API wrapper objects we serialize embedder-controled data for each
    /// object.
    pub unsafe fn serialize_api_wrapper_fields(&self, js_object: DirectHandle<JSObject>) {
        // DCHECK(is_js_api_wrapper_object(*js_object));
        let cpp_heap_pointer = CppHeapObjectWrapper::from_js_object(js_object.deref())
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(self.isolate()), ANY_CPP_HEAP_POINTER);
        let callback_data = self.serialize_embedder_fields.api_wrapper_callback.p();
        if callback_data.callback.is_none() && cpp_heap_pointer.is_null() {
            // No need to serialize anything as empty handles or handles pointing to
            // null objects will be preserved.
            return;
        }
        rt::dcheck!(callback_data.callback.is_some());
        let data: StartupData = rt::known(callback_data.callback)(
            rt::same_bytes(Utils::to_local_js_object(js_object)),
            cpp_heap_pointer.raw(),
            callback_data.data.raw(),
        );
        if data_is_empty(data) {
            return;
        }
        let reference = self.reference_map().lookup_reference(js_object.deref().base);
        rt::dcheck!(!reference.is_null());
        // DCHECK(reference->is_back_reference());
        self.api_wrapper_sink.put(SerializerDeserializer::NEW_OBJECT, c"api wrapper field holder".p());
        self.api_wrapper_sink.put_uint30(reference.back_ref_index(), c"BackRefIndex".p());
        self.api_wrapper_sink.put_uint30(data.raw_size as u32, c"api wrapper raw field data size".p());
        self.api_wrapper_sink.put_raw(data.data.cast(), data.raw_size as usize, c"api wrapper raw field data".p());
    }

    pub unsafe fn serialize_object_with_embedder_fields<V8Type: Copy, UserCallback: Copy, T: Copy>(
        &self,
        data_holder: Handle_2<V8Type>,
        embedder_fields_count: i32,
        wrapper: Option<unsafe fn(i32, bool, UserCallback, usize) -> StartupData>,
        user_callback: UserCallback,
        api_obj: Local<T>,
    ) where
        EmbedderDataSlot: New<V8Type>,
    {
        let no_gc = DisallowGarbageCollection::new();
        check_gt!(embedder_fields_count, 0, c"embedder_fields_count > 0");
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(self.isolate()));
        let mut raw_obj = data_holder.deref();
        rt::scoped!(vector<usize, allocator<usize>>, original_embedder_values = vector::<usize, allocator<usize>>::new());
        rt::scoped!(vector<StartupData, allocator<StartupData>>, serialized_data = vector::<StartupData, allocator<StartupData>>::new());
        rt::scoped!(VectorBool, should_clear_slot = VectorBool::new());
        // 1) Iterate embedder fields. Hold onto the original value of the fields.
        //    Ignore references to heap objects since these are to be handled by the
        //    serializer. For aligned pointers, call the serialize callback. Hold
        //    onto the result.
        for i in 0..embedder_fields_count {
            let slot = <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i);
            original_embedder_values.emplace_back_with_arg_6::<usize, _>(
                slot.load_raw(IsolateForPointerCompression::new(self.isolate()), no_gc),
            );
            let object = slot.load_tagged();
            if is_heap_object(object) {
                // DCHECK(is_valid_heap_object(isolate()->heap(), Cast<HeapObject>(object)));
                serialized_data.push_back_move(StartupData { data: Ptr::null(), raw_size: 0 });
                should_clear_slot.push_back(Ptr::to(&mut false));
            } else {
                let data: StartupData =
                    rt::known(wrapper)(i, object.eq(Smi::zero().base), user_callback, rt::same_bytes(api_obj));
                serialized_data.push_back_copy(data);
                let clear_slot = !data_is_empty(data) || slot.must_clear_during_serialization(no_gc);
                should_clear_slot.push_back(clear_slot.p());
            }
        }
        // 2) Prevent embedder fields that are not V8 objects from ending up in the
        //    blob.  This is done separately to step 1 so as to not interleave with
        //    embedder callbacks.
        for i in 0..embedder_fields_count {
            if should_clear_slot.index_mut(i as usize).to_bool() {
                Ptr::to(&mut <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i)).store_raw(
                    IsolateForPointerCompression::new(self.isolate()),
                    NULL_ADDRESS,
                    no_gc,
                );
            }
        }
        // 3) Serialize the object. References from embedder fields to heap objects or
        //    smis are serialized regularly.
        Ptr::to(
            &mut rt::scoped(SerializerObjectSerializer::new(
                self.p().cast(),
                Handle_2::from_handle(data_holder),
                self.sink.p(),
            ))
            .0,
        )
        .serialize(SerializerDeserializerSlotType::AnySlot);
        // Reload raw pointer.
        raw_obj = data_holder.deref();
        // 4) Obtain back reference for the serialized object.
        let reference = self.reference_map().lookup_reference(raw_obj.base);
        // DCHECK_NOT_NULL(reference);
        // DCHECK(reference->is_back_reference());
        // 5) Write data returned by the embedder callbacks into a separate sink,
        //    headed by the back reference. Restore the original embedder fields.
        for i in 0..embedder_fields_count {
            let data = *serialized_data.index_mut(i as usize);
            if !should_clear_slot.index_mut(i as usize).to_bool() {
                continue;
            }
            // Restore original values from cleared fields.
            Ptr::to(&mut <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i)).store_raw(
                IsolateForPointerCompression::new(self.isolate()),
                *original_embedder_values.index_mut(i as usize),
                no_gc,
            );
            if data_is_empty(data) {
                continue;
            }
            self.embedder_fields_sink.put(SerializerDeserializer::NEW_OBJECT, c"embedder field holder".p());
            self.embedder_fields_sink.put_uint30(reference.back_ref_index(), c"BackRefIndex".p());
            self.embedder_fields_sink.put_uint30(i as u32, c"embedder field index".p());
            self.embedder_fields_sink.put_uint30(data.raw_size as u32, c"embedder fields data size".p());
            self.embedder_fields_sink.put_raw(data.data.cast(), data.raw_size as usize, c"embedder fields data".p());
            if !data.data.is_null() {
                rt::operator_delete_array(data.data.cast::<rt::c_void>());
            }
        }
        // 6) The content of the separate sink is appended eventually to the default
        //    sink. The ensures that during deserialization, we call the deserializer
        //    callback at the end, and can guarantee that the deserialized objects are
        //    in a consistent state. See ContextSerializer::Serialize.
    }

    pub unsafe fn check_rehashability(&self, obj: TaggedHeapObject) {
        if !self.can_be_rehashed {
            return;
        }
        if !obj.needs_rehashing() {
            return;
        }
        if obj.can_be_rehashed() {
            return;
        }
        self.m().can_be_rehashed = false;
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/context_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
