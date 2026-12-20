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
use crate::lib::optional::{NULLOPT, OptionalFnFunction_4, optional};
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check_gt;
use crate::src::common::assert_scope::{DisallowCompilation, DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::instance_type;
use crate::src::objects::casting::cast;
use crate::src::objects::code_kind::CodeKind;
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
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializeEmbedderFieldsCallback, SerializerDeserializer, SerializerDeserializerSlotType,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::startup_serializer::StartupSerializer;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::heap_object::is_internalized_string_heap_object,
    src::objects::heap_object::is_native_context_heap_object,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSerializer {
    pub base: Serializer,
    pub startup_serializer: *mut StartupSerializer,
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

impl ContextSerializer {
    #[inline]
    pub unsafe fn can_be_rehashed(this: *const Self) -> bool { (*this).can_be_rehashed }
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
    pub trusted_serializer: unsafe fn(*mut ContextSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut ContextSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ContextSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSerializer) { ContextSerializer::destroy(this) }
}

pub static CONTEXT_SERIALIZER_VTABLE: rt::Const<(rt::VTable<ContextSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContextSerializerVtable {
            destroy: ContextSerializer::destroy,
            delete: |p0| unsafe {
                ContextSerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Serializer::visit_root_pointers(
                    p0 as *mut Serializer,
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
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
            serialize_deferred_object: |p0, p1| unsafe {
                Serializer::serialize_deferred_object(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_object_impl: |p0, p1, p2| unsafe {
                ContextSerializer::serialize_object_impl(
                    p0,
                    rt::same_bytes(p1),
                    SerializerDeserializerSlotType::from_raw(p2),
                )
            },
            must_be_deferred: |p0, p1| unsafe {
                Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
                Serializer::serialize_sliced_strings_as_sequential_strings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer_mut(p0 as *mut Serializer) },
            serialize_trusted_external_reference: |p0, p1, p2| unsafe {
                Serializer::serialize_trusted_external_reference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

impl ContextSerializer {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: Flags<u32, u32, u32>,
        startup_serializer: *mut StartupSerializer,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        Serializer::construct(this as *mut Serializer, isolate, flags);
        *(this as *mut *const rt::Table) = rt::table!(CONTEXT_SERIALIZER_VTABLE);
        (*this).startup_serializer = startup_serializer;
        (*this).serialize_embedder_fields = callback;
        (*this).can_be_rehashed = true;
        (*this).context = Tagged::new();
        (*this).embedder_fields_sink = SnapshotByteSink::new();
        (*this).api_wrapper_sink = SnapshotByteSink::new();
        Serializer::initialize_code_address_map(this as *mut Serializer);
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(CONTEXT_SERIALIZER_VTABLE);
        Serializer::output_statistics(this as *mut Serializer, c"ContextSerializer".as_ptr());
        SnapshotByteSink::destroy(&raw mut (*this).api_wrapper_sink);
        SnapshotByteSink::destroy(&raw mut (*this).embedder_fields_sink);
        Serializer::destroy(this as *mut Serializer);
    }

    /// Serialize the objects reachable from a single object pointer.
    pub unsafe fn serialize(this: *mut Self, o: *mut Tagged<Context>, no_gc: *const DisallowGarbageCollection) {
        (*this).context = *o;
        rt::dcheck!(is_native_context_heap_object((*this).context.base));
        // Upon deserialization, references to the global proxy and its map will be
        // replaced.
        SerializerReferenceMap::add_attached_reference(
            Serializer::reference_map(this as *mut Serializer),
            Context::global_proxy((*this).context.arrow()).base,
        );
        SerializerReferenceMap::add_attached_reference(
            Serializer::reference_map(this as *mut Serializer),
            HeapObject::map(Context::global_proxy((*this).context.arrow()).arrow() as *const HeapObject).base,
        );
        // DCHECK(!IsUndefined(context->global_object()));
        // Reset math random cache to get fresh random numbers.
        MathRandom::reset_context((*this).context);
        RootVisitor::visit_root_pointer(
            this as *mut RootVisitor,
            Root::StartupObjectCache,
            ptr::null(),
            FullObjectSlot::with_object(&raw mut (*o).base.base),
        );
        Serializer::serialize_deferred_objects(this as *mut Serializer);
        // Add section for embedder-serialized embedder fields.
        if !vector::empty(SnapshotByteSink::data(&raw const (*this).embedder_fields_sink)) {
            SnapshotByteSink::put(
                &raw mut (*this).base.sink,
                SerializerDeserializer::EMBEDDER_FIELDS_DATA,
                c"embedder fields data".as_ptr(),
            );
            SnapshotByteSink::append(&raw mut (*this).base.sink, &raw const (*this).embedder_fields_sink);
            SnapshotByteSink::put(
                &raw mut (*this).base.sink,
                SerializerDeserializer::SYNCHRONIZE,
                c"Finished with embedder fields data".as_ptr(),
            );
        }
        // Add section for embedder-serializer API wrappers.
        if !vector::empty(SnapshotByteSink::data(&raw const (*this).api_wrapper_sink)) {
            SnapshotByteSink::put(
                &raw mut (*this).base.sink,
                SerializerDeserializer::API_WRAPPER_FIELDS_DATA,
                c"api wrapper fields data".as_ptr(),
            );
            SnapshotByteSink::append(&raw mut (*this).base.sink, &raw const (*this).api_wrapper_sink);
            SnapshotByteSink::put(
                &raw mut (*this).base.sink,
                SerializerDeserializer::SYNCHRONIZE,
                c"Finished with api wrapper fields data".as_ptr(),
            );
        }
        Serializer::optimize_back_references(this as *mut Serializer);
        Serializer::pad(this as *mut Serializer, 0);
    }
}

pub unsafe fn internal_field_serialize_wrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeInternalFieldsCallback,
    api_obj: Local<Object>,
) -> StartupData {
    // If no serializer is provided and the field was empty, we
    // serialize it by default to nullptr.
    if user_callback.callback.is_none() && field_is_nullptr {
        return StartupData { data: ptr::null(), raw_size: 0 };
    }
    rt::dcheck!(user_callback.callback.is_some());
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data)
}

pub unsafe fn internal_field_serialize_wrapper_plain(
    p0: i32,
    p1: bool,
    p2: SerializeInternalFieldsCallback,
    p3: usize,
) -> StartupData {
    internal_field_serialize_wrapper(p0, p1, p2, rt::same_bytes(p3))
}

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
        return StartupData { data: ptr::null(), raw_size: 0 };
    }
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data)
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
    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        rt::dcheck!(!Serializer::object_is_bytecode_handler(this as *const Serializer, obj.deref_heap_object())); // Only referenced in dispatch table.
        if !Serializer::allow_active_isolate_for_testing(this as *const Serializer) {
            // When serializing a snapshot intended for real use, we should not end up
            // at another native context.
            // But in test scenarios there is no way to avoid this. Since we only
            // serialize a single context in these cases, and this context does not
            // have to be executable, we can simply ignore this.
            // DCHECK_IMPLIES(IsNativeContext(*obj), *obj == context);
        }
        let raw = obj.deref_heap_object();
        if Serializer::serialize_root(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::serialize_read_only_object_reference(this as *mut Serializer, raw, &raw mut (*this).base.sink) {
            return;
        }
        if Serializer::serialize_back_reference(this as *mut Serializer, raw) {
            return;
        }
        if StartupSerializer::serialize_using_shared_heap_object_cache(
            (*this).startup_serializer,
            &raw mut (*this).base.sink,
            obj,
        ) {
            return;
        }
        if Self::should_be_in_the_startup_object_cache(this, obj.deref_heap_object()) {
            StartupSerializer::serialize_using_startup_object_cache(
                (*this).startup_serializer,
                &raw mut (*this).base.sink,
                obj,
            );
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
        let instance_type = Map::instance_type(HeapObject::map(obj.arrow_heap_object().arrow()).arrow());
        if is_feedback_vector(instance_type) {
            // Clear literal boilerplates and feedback.
            FeedbackVector::clear_slots(
                cast::<FeedbackVector, HeapObject, _, Handle<FeedbackVector>>(obj).arrow().arrow(),
                Serializer::isolate(this as *const Serializer),
            );
        } else if is_js_object(instance_type) {
            let js_obj = cast::<JSObject, HeapObject, _, Handle<JSObject>>(obj);
            let embedder_fields_count = JSObject::get_embedder_field_count(js_obj.arrow().arrow());
            if embedder_fields_count > 0 {
                // DCHECK(!js_obj->needs_rehashing());
                let api_obj = Utils::to_local::<_, Object>(js_obj);
                let user_callback = (*this).serialize_embedder_fields.js_object_callback;
                Self::serialize_object_with_embedder_fields(
                    this,
                    js_obj,
                    embedder_fields_count,
                    Some(internal_field_serialize_wrapper_plain),
                    user_callback,
                    api_obj,
                );
                if is_js_api_wrapper_object(js_obj.deref().base) {
                    Self::serialize_api_wrapper_fields(this, DirectHandle::from_handle(js_obj));
                }
                return;
            }
            if is_js_function(instance_type) {
                // Unconditionally reset the JSFunction to its SFI's code, since we can't
                // serialize optimized code anyway.
                let closure = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(obj.deref_heap_object());
                if SharedFunctionInfo::has_bytecode_array(JSFunction::shared(closure.arrow()).arrow()) {
                    JSFunction::set_interrupt_budget(
                        closure.arrow(),
                        Serializer::isolate(this as *const Serializer),
                        BudgetModification::Reset,
                        optional::<CodeKind>::new_code_kind(),
                    );
                }
                JSFunction::reset_if_code_flushed(
                    closure.arrow(),
                    Serializer::isolate(this as *const Serializer),
                    &mut rt::scoped(OptionalFnFunction_4::from_nullopt_t(NULLOPT)).0,
                );
                if JSFunction::is_compiled(
                    closure.arrow(),
                    IsolateForSandbox::new(Serializer::isolate(this as *const Serializer)),
                ) {
                    if SharedFunctionInfo::has_baseline_code(JSFunction::shared(closure.arrow()).arrow()) {
                        SharedFunctionInfo::flush_baseline_code(JSFunction::shared(closure.arrow()).arrow());
                    }
                    let sfi_code = SharedFunctionInfo::get_code(
                        JSFunction::shared(closure.arrow()).arrow(),
                        Serializer::isolate(this as *const Serializer),
                    );
                    if !sfi_code.base.base.safe_equals(
                        JSFunction::code(
                            closure.arrow(),
                            IsolateForSandbox::new(Serializer::isolate(this as *const Serializer)),
                        )
                        .base
                        .base,
                    ) {
                        JSFunction::update_code(
                            closure.arrow(),
                            Serializer::isolate(this as *const Serializer),
                            sfi_code,
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
        } else if is_embedder_data_array(instance_type)
            && !Serializer::allow_active_isolate_for_testing(this as *const Serializer)
        {
            // DCHECK_EQ(*obj, context->embedder_data());
            let embedder_data = cast::<EmbedderDataArray, HeapObject, _, Handle<EmbedderDataArray>>(obj);
            let embedder_fields_count = EmbedderDataArray::length(embedder_data.arrow().arrow());
            if EmbedderDataArray::length(embedder_data.arrow().arrow()) > 0 {
                let context_handle =
                    DirectHandle::with_object((*this).context, Serializer::isolate(this as *const Serializer));
                let api_obj = Utils::to_local_native_context(cast::<NativeContext, Context, _, _>(context_handle));
                let user_callback = (*this).serialize_embedder_fields.context_callback;
                Self::serialize_object_with_embedder_fields(
                    this,
                    embedder_data,
                    embedder_fields_count,
                    Some(context_data_serialize_wrapper_plain),
                    user_callback,
                    api_obj,
                );
                return;
            }
        }
        Self::check_rehashability(this, obj.deref_heap_object());
        // Object has not yet been serialized.  Serialize it here.
        rt::scoped!(
            SerializerObjectSerializer,
            serializer = SerializerObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.sink)
        );
        SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
        if instance_type::is_js_api_wrapper_object(instance_type) {
            Self::serialize_api_wrapper_fields(
                this,
                DirectHandle::from_handle(cast::<JSObject, HeapObject, _, Handle<JSObject>>(obj)),
            );
        }
    }

    pub unsafe fn should_be_in_the_startup_object_cache(this: *mut Self, o: TaggedHeapObject) -> bool {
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
            || HeapObject::map(o.arrow()).base.base.eq(ReadOnlyRoots::from_isolate(Serializer::isolate(
                this as *const Serializer,
            ))
            .fixed_cow_array_map()
            .base
            .base
            .base)
    }
}

pub unsafe fn data_is_empty(data: StartupData) -> bool { data.raw_size == 0 }

impl ContextSerializer {
    /// For JS API wrapper objects we serialize embedder-controled data for each
    /// object.
    pub unsafe fn serialize_api_wrapper_fields(this: *mut Self, js_object: DirectHandle<JSObject>) {
        // DCHECK(is_js_api_wrapper_object(*js_object));
        let cpp_heap_pointer = CppHeapObjectWrapper::from_js_object(js_object.deref()).get_cpp_heap_wrappable(
            IsolateForPointerCompression::new(Serializer::isolate(this as *const Serializer)),
            ANY_CPP_HEAP_POINTER,
        );
        let callback_data = &raw const (*this).serialize_embedder_fields.api_wrapper_callback;
        if (*callback_data).callback.is_none() && cpp_heap_pointer.is_null() {
            // No need to serialize anything as empty handles or handles pointing to
            // null objects will be preserved.
            return;
        }
        rt::dcheck!((*callback_data).callback.is_some());
        let data: StartupData = rt::known((*callback_data).callback)(
            rt::same_bytes(Utils::to_local_js_object(js_object)),
            cpp_heap_pointer,
            (*callback_data).data,
        );
        if data_is_empty(data) {
            return;
        }
        let reference = SerializerReferenceMap::lookup_reference(
            Serializer::reference_map(this as *mut Serializer),
            js_object.deref().base,
        );
        rt::dcheck!(!reference.is_null());
        // DCHECK(reference->is_back_reference());
        SnapshotByteSink::put(
            &raw mut (*this).api_wrapper_sink,
            SerializerDeserializer::NEW_OBJECT,
            c"api wrapper field holder".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).api_wrapper_sink,
            (*reference).back_ref_index(),
            c"BackRefIndex".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).api_wrapper_sink,
            data.raw_size as u32,
            c"api wrapper raw field data size".as_ptr(),
        );
        SnapshotByteSink::put_raw(
            &raw mut (*this).api_wrapper_sink,
            data.data as *const u8,
            data.raw_size as usize,
            c"api wrapper raw field data".as_ptr(),
        );
    }

    pub unsafe fn serialize_object_with_embedder_fields<V8Type: Copy, UserCallback: Copy, T: Copy>(
        this: *mut Self,
        data_holder: Handle<V8Type>,
        embedder_fields_count: i32,
        wrapper: Option<unsafe fn(i32, bool, UserCallback, usize) -> StartupData>,
        user_callback: UserCallback,
        api_obj: Local<T>,
    ) where
        EmbedderDataSlot: New<V8Type>,
    {
        let no_gc = DisallowGarbageCollection::new();
        check_gt!(embedder_fields_count, 0, c"embedder_fields_count > 0");
        rt::object!(
            no_js = DisallowJavascriptExecution::construct_with_isolate(Serializer::isolate(this as *const Serializer))
        );
        rt::object!(
            no_compile = DisallowCompilation::construct_with_isolate(Serializer::isolate(this as *const Serializer))
        );
        let mut raw_obj = data_holder.deref();
        rt::scoped!(vector<usize, allocator<usize>>, original_embedder_values = vector::<usize, allocator<usize>>::new());
        rt::scoped!(vector<StartupData, allocator<StartupData>>, serialized_data = vector::<StartupData, allocator<StartupData>>::new());
        rt::scoped!(VectorBool, should_clear_slot = VectorBool::new());
        // 1) Iterate embedder fields. Hold onto the original value of the fields.
        //    Ignore references to heap objects since these are to be handled by the
        //    serializer. For aligned pointers, call the serialize callback. Hold
        //    onto the result.
        for i in 0..embedder_fields_count {
            let mut slot = <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i);
            vector::emplace_back_with_arg_usize(
                &raw mut original_embedder_values,
                slot.load_raw(IsolateForPointerCompression::new(Serializer::isolate(this as *const Serializer)), no_gc),
            );
            let object = slot.load_tagged();
            if is_heap_object(object) {
                // DCHECK(is_valid_heap_object(isolate()->heap(), Cast<HeapObject>(object)));
                vector::push_back(&raw mut serialized_data, StartupData { data: ptr::null(), raw_size: 0 });
                VectorBool::push_back(&raw mut should_clear_slot, &false);
            } else {
                let data: StartupData =
                    rt::known(wrapper)(i, object.base.eq(Smi::zero().base), user_callback, rt::same_bytes(api_obj));
                vector::push_back_copy(&raw mut serialized_data, data);
                let clear_slot =
                    !data_is_empty(data) || EmbedderDataSlot::must_clear_during_serialization(&raw mut slot, no_gc);
                VectorBool::push_back(&raw mut should_clear_slot, &raw const clear_slot);
            }
        }
        // 2) Prevent embedder fields that are not V8 objects from ending up in the
        //    blob.  This is done separately to step 1 so as to not interleave with
        //    embedder callbacks.
        for i in 0..embedder_fields_count {
            if VectorBool::index_mut(&raw mut should_clear_slot, i as usize).to_bool() {
                EmbedderDataSlot::store_raw(
                    &mut <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i),
                    IsolateForPointerCompression::new(Serializer::isolate(this as *const Serializer)),
                    NULL_ADDRESS,
                    no_gc,
                );
            }
        }
        // 3) Serialize the object. References from embedder fields to heap objects or
        //    smis are serialized regularly.
        SerializerObjectSerializer::serialize(
            &mut rt::scoped(SerializerObjectSerializer::new(
                this as *mut Serializer,
                Handle::from_handle(data_holder),
                &raw mut (*this).base.sink,
            ))
            .0,
            SerializerDeserializerSlotType::AnySlot,
        );
        // Reload raw pointer.
        raw_obj = data_holder.deref();
        // 4) Obtain back reference for the serialized object.
        let reference =
            SerializerReferenceMap::lookup_reference(Serializer::reference_map(this as *mut Serializer), raw_obj.base);
        // DCHECK_NOT_NULL(reference);
        // DCHECK(reference->is_back_reference());
        // 5) Write data returned by the embedder callbacks into a separate sink,
        //    headed by the back reference. Restore the original embedder fields.
        for i in 0..embedder_fields_count {
            let data = *vector::index_mut(&raw mut serialized_data, i as usize);
            if !VectorBool::index_mut(&raw mut should_clear_slot, i as usize).to_bool() {
                continue;
            }
            // Restore original values from cleared fields.
            EmbedderDataSlot::store_raw(
                &mut <EmbedderDataSlot as New<V8Type>>::new(raw_obj, i),
                IsolateForPointerCompression::new(Serializer::isolate(this as *const Serializer)),
                *vector::index_mut(&raw mut original_embedder_values, i as usize),
                no_gc,
            );
            if data_is_empty(data) {
                continue;
            }
            SnapshotByteSink::put(
                &raw mut (*this).embedder_fields_sink,
                SerializerDeserializer::NEW_OBJECT,
                c"embedder field holder".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                &raw mut (*this).embedder_fields_sink,
                (*reference).back_ref_index(),
                c"BackRefIndex".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                &raw mut (*this).embedder_fields_sink,
                i as u32,
                c"embedder field index".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                &raw mut (*this).embedder_fields_sink,
                data.raw_size as u32,
                c"embedder fields data size".as_ptr(),
            );
            SnapshotByteSink::put_raw(
                &raw mut (*this).embedder_fields_sink,
                data.data as *const u8,
                data.raw_size as usize,
                c"embedder fields data".as_ptr(),
            );
            if !(data.data as *mut i8).is_null() {
                rt::operator_delete_array(data.data as *mut rt::c_void);
            }
        }
        // 6) The content of the separate sink is appended eventually to the default
        //    sink. The ensures that during deserialization, we call the deserializer
        //    callback at the end, and can guarantee that the deserialized objects are
        //    in a consistent state. See ContextSerializer::Serialize.
    }

    pub unsafe fn check_rehashability(this: *mut Self, obj: TaggedHeapObject) {
        if !(*this).can_be_rehashed {
            return;
        }
        if !HeapObject::needs_rehashing(obj.arrow()) {
            return;
        }
        if HeapObject::can_be_rehashed(obj.arrow()) {
            return;
        }
        (*this).can_be_rehashed = false;
    }
}
