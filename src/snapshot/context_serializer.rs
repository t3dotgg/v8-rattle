// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-serializer.cc, src/snapshot/context-serializer.h

use crate::include::v8_internal::{ExternalPointerTag, kNullAddress};
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_sandbox::kAnyCppHeapPointer;
use crate::include::v8_snapshot::{SerializeContextDataCallback, SerializeInternalFieldsCallback, StartupData};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_fn_667c0;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_function_fn_0_1039c, __Cr_optional_15d95, __Cr_optional_695cf,
};
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_JsType, vector_StartupData};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal};
use crate::src::common::assert_scope::{
    DisallowCompilation, DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d,
};
use crate::src::common::globals::GarbageCollector;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::numbers::math_random::MathRandom;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::cpp_heap_object_wrapper::CppHeapObjectWrapper;
use crate::src::objects::embedder_data_array::EmbedderDataArray;
use crate::src::objects::embedder_data_slot::EmbedderDataSlot;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{
    HeapObject, IsAccessorInfo_Tagged_HeapObject, IsClassPositions_Tagged_HeapObject, IsCode_Tagged_HeapObject,
    IsHeapNumber_Tagged_HeapObject, IsInstructionStream, IsInterceptorInfo, IsJSApiWrapperObject,
    IsName_Tagged_HeapObject, IsScopeInfo_Tagged_HeapObject, IsScript_Tagged_HeapObject,
    IsSharedFunctionInfo_Tagged_HeapObject, IsTemplateInfo_Tagged_HeapObject,
};
use crate::src::objects::instance_type::{
    IsEmbedderDataArray_InstanceType, IsFeedbackVector_InstanceType, IsJSApiWrapperObject_InstanceType,
    IsJSFunction_InstanceType, IsJSObject_InstanceType,
};
use crate::src::objects::js_function::{JSFunction, budget_modification};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{Serializer, Serializer_ObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializeEmbedderFieldsCallback, SerializerDeserializer, SerializerDeserializer_SlotType,
    serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::startup_serializer::StartupSerializer;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;

impl ContextSerializer {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        flags: Flags<u32, u32>,
        startup_serializer: *mut StartupSerializer,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        Serializer::ctor(this as *mut Serializer, isolate, flags);
        *(this as *mut *const rt::Table) = &raw const ContextSerializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).startup_serializer_ = startup_serializer;
        (*this).serialize_embedder_fields_ = callback;
        (*this).can_be_rehashed_ = true;
        (*this).context_ = internal_Tagged_c3d49::<Context, Tagged_HeapObject>::new();
        (*this).embedder_fields_sink_ = SnapshotByteSink::new();
        (*this).api_wrapper_sink_ = SnapshotByteSink::new();
        Serializer::InitializeCodeAddressMap(this as *mut Serializer);
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const ContextSerializer_VTABLE.0.0.slots as *const rt::Table;
        Serializer::OutputStatistics(this as *mut Serializer, c"ContextSerializer".as_ptr());
        SnapshotByteSink::dtor(&raw mut (*this).api_wrapper_sink_);
        SnapshotByteSink::dtor(&raw mut (*this).embedder_fields_sink_);
        Serializer::dtor(this as *mut Serializer);
    }

    /// Serialize the objects reachable from a single object pointer.
    pub unsafe fn Serialize(
        this: *mut Self,
        o: *mut internal_Tagged_c3d49<Context, Tagged_HeapObject>,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        (*this).context_ = *o;
        // Upon deserialization, references to the global proxy and its map will be
        // replaced.
        SerializerReferenceMap::AddAttachedReference(
            Serializer::reference_map(this as *mut Serializer),
            Context::global_proxy((*this).context_.op_arrow()).base,
        );
        SerializerReferenceMap::AddAttachedReference(
            Serializer::reference_map(this as *mut Serializer),
            HeapObject::map(Context::global_proxy((*this).context_.op_arrow()).op_arrow() as *const HeapObject).base,
        );
        // Reset math random cache to get fresh random numbers.
        MathRandom::ResetContext((*this).context_);
        RootVisitor::VisitRootPointer(
            this as *mut RootVisitor,
            root::kStartupObjectCache,
            std::ptr::null::<i8>(),
            FullObjectSlot::new_TaggedImpl_1_usize_ptr(&raw mut (*o).base.base),
        );
        Serializer::SerializeDeferredObjects(this as *mut Serializer);
        // Add section for embedder-serialized embedder fields.
        if !vector_JsType::empty(SnapshotByteSink::data(&raw const (*this).embedder_fields_sink_)) {
            SnapshotByteSink::Put(
                &raw mut (*this).base.sink_,
                SerializerDeserializer::kEmbedderFieldsData,
                c"embedder fields data".as_ptr(),
            );
            SnapshotByteSink::Append(&raw mut (*this).base.sink_, &raw const (*this).embedder_fields_sink_);
            SnapshotByteSink::Put(
                &raw mut (*this).base.sink_,
                SerializerDeserializer::kSynchronize,
                c"Finished with embedder fields data".as_ptr(),
            );
        }
        // Add section for embedder-serializer API wrappers.
        if !vector_JsType::empty(SnapshotByteSink::data(&raw const (*this).api_wrapper_sink_)) {
            SnapshotByteSink::Put(
                &raw mut (*this).base.sink_,
                SerializerDeserializer::kApiWrapperFieldsData,
                c"api wrapper fields data".as_ptr(),
            );
            SnapshotByteSink::Append(&raw mut (*this).base.sink_, &raw const (*this).api_wrapper_sink_);
            SnapshotByteSink::Put(
                &raw mut (*this).base.sink_,
                SerializerDeserializer::kSynchronize,
                c"Finished with api wrapper fields data".as_ptr(),
            );
        }
        Serializer::OptimizeBackReferences(this as *mut Serializer);
        Serializer::Pad(this as *mut Serializer, 0);
    }
}

pub unsafe fn InternalFieldSerializeWrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeInternalFieldsCallback,
    api_obj: Local<Object>,
) -> StartupData {
    // If no serializer is provided and the field was empty, we
    // serialize it by default to nullptr.
    if user_callback.callback.is_none() && field_is_nullptr {
        return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
    }
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data)
}

pub unsafe fn InternalFieldSerializeWrapper_plain(
    p0: i32,
    p1: bool,
    p2: SerializeInternalFieldsCallback,
    p3: usize,
) -> StartupData {
    InternalFieldSerializeWrapper(p0, p1, p2, rt::same_bytes(p3))
}

pub unsafe fn ContextDataSerializeWrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeContextDataCallback,
    api_obj: Local<crate::include::v8_context::Context>,
) -> StartupData {
    // For compatibility, we do not require all non-null context pointer
    // fields to be serialized by a proper user callback. Instead, if no
    // user callback is provided, we serialize it verbatim, which was
    // the old behavior before we introduce context data callbacks.
    if user_callback.callback.is_none() {
        return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
    }
    rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data)
}

pub unsafe fn ContextDataSerializeWrapper_plain(
    p0: i32,
    p1: bool,
    p2: SerializeContextDataCallback,
    p3: usize,
) -> StartupData {
    ContextDataSerializeWrapper(p0, p1, p2, rt::same_bytes(p3))
}

impl ContextSerializer {
    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        if !Serializer::allow_active_isolate_for_testing(this as *const Serializer) {
            // When serializing a snapshot intended for real use, we should not end up
            // at another native context.
            // But in test scenarios there is no way to avoid this. Since we only
            // serialize a single context in these cases, and this context does not
            // have to be executable, we can simply ignore this.
        }
        let raw = obj.internal_op_deref_const_34859();
        if Serializer::SerializeRoot(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::SerializeReadOnlyObjectReference(this as *mut Serializer, raw, &raw mut (*this).base.sink_) {
            return;
        }
        if Serializer::SerializeBackReference(this as *mut Serializer, raw) {
            return;
        }
        if StartupSerializer::SerializeUsingSharedHeapObjectCache(
            (*this).startup_serializer_,
            &raw mut (*this).base.sink_,
            obj,
        ) {
            return;
        }
        if Self::ShouldBeInTheStartupObjectCache(this, obj.internal_op_deref_const_34859()) {
            StartupSerializer::SerializeUsingStartupObjectCache(
                (*this).startup_serializer_,
                &raw mut (*this).base.sink_,
                obj,
            );
            return;
        }
        // Pointers from the context snapshot to the objects in the startup snapshot
        // should go through the root array or through the startup object cache.
        // If this is not the case you may have to add something to the root array.
        // All the internalized strings that the context snapshot needs should be
        // either in the root table or in the shared heap object cache.
        // Function and object templates are not context specific.
        let instance_type =
            Map::instance_type(HeapObject::map(obj.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow());
        if IsFeedbackVector_InstanceType(instance_type) {
            // Clear literal boilerplates and feedback.
            FeedbackVector::ClearSlots(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, FeedbackVector>(
                    obj,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                Serializer::isolate(this as *const Serializer),
            );
        } else if IsJSObject_InstanceType(instance_type) {
            let js_obj =
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, JSObject>(obj, SourceLocation::CurrentIfDebug());
            let embedder_fields_count =
                JSObject::GetEmbedderFieldCount(js_obj.internal_op_arrow_const_e867b().op_arrow());
            if embedder_fields_count > 0 {
                let api_obj = Utils::ToLocal_Handle_JSObject(js_obj);
                let user_callback = (*this).serialize_embedder_fields_.js_object_callback;
                Self::SerializeObjectWithEmbedderFields_JSObject_fn_f652(
                    this,
                    js_obj,
                    embedder_fields_count,
                    Some(InternalFieldSerializeWrapper_plain),
                    user_callback,
                    api_obj,
                );
                if IsJSApiWrapperObject(js_obj.internal_op_deref_const_a21ff().base) {
                    Self::SerializeApiWrapperFields(this, DirectHandle::<JSObject>::internal_new_T_674_f08ef(js_obj));
                }
                return;
            }
            if IsJSFunction_InstanceType(instance_type) {
                // Unconditionally reset the JSFunction to its SFI's code, since we can't
                // serialize optimized code anyway.
                let closure = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                    obj.internal_op_deref_const_34859(),
                    SourceLocation::CurrentIfDebug(),
                );
                if SharedFunctionInfo::HasBytecodeArray(JSFunction::shared(closure.op_arrow()).op_arrow()) {
                    JSFunction::SetInterruptBudget(
                        closure.op_arrow(),
                        Serializer::isolate(this as *const Serializer),
                        budget_modification::kReset,
                        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                    );
                }
                JSFunction::ResetIfCodeFlushed(
                    closure.op_arrow(),
                    Serializer::isolate(this as *const Serializer),
                    &mut rt::scoped(__Cr_optional_695cf::<
                        __Cr_function_fn_667c0,
                        __Cr___optional_move_base_function_fn_0_1039c,
                    >::__Cr_new_nullopt_t_77985(nullopt))
                    .0,
                );
                if JSFunction::is_compiled(
                    closure.op_arrow(),
                    IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                ) {
                    if SharedFunctionInfo::HasBaselineCode(JSFunction::shared(closure.op_arrow()).op_arrow()) {
                        SharedFunctionInfo::FlushBaselineCode(JSFunction::shared(closure.op_arrow()).op_arrow());
                    }
                    let sfi_code = SharedFunctionInfo::GetCode(
                        JSFunction::shared(closure.op_arrow()).op_arrow(),
                        Serializer::isolate(this as *const Serializer),
                    );
                    if !sfi_code.base.base.SafeEquals_1(
                        JSFunction::code(
                            closure.op_arrow(),
                            IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                        )
                        .base
                        .base,
                    ) {
                        JSFunction::UpdateCode(
                            closure.op_arrow(),
                            Serializer::isolate(this as *const Serializer),
                            sfi_code,
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
            }
        } else if IsEmbedderDataArray_InstanceType(instance_type)
            && !Serializer::allow_active_isolate_for_testing(this as *const Serializer)
        {
            let embedder_data = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, EmbedderDataArray>(
                obj,
                SourceLocation::CurrentIfDebug(),
            );
            let embedder_fields_count =
                EmbedderDataArray::length(embedder_data.internal_op_arrow_const_e867b().op_arrow());
            if EmbedderDataArray::length(embedder_data.internal_op_arrow_const_e867b().op_arrow()) > 0 {
                let context_handle = DirectHandle::<Context>::internal_new_T_Isolate_ptr_439a9(
                    (*this).context_,
                    Serializer::isolate(this as *const Serializer),
                );
                let api_obj = Utils::ToLocal_DirectHandle_NativeContext(internal_Cast_T_SourceLocation_520_cef79::<
                    Context,
                    NativeContext,
                >(
                    context_handle,
                    SourceLocation::CurrentIfDebug(),
                ));
                let user_callback = (*this).serialize_embedder_fields_.context_callback;
                Self::SerializeObjectWithEmbedderFields_0b07(
                    this,
                    embedder_data,
                    embedder_fields_count,
                    Some(ContextDataSerializeWrapper_plain),
                    user_callback,
                    api_obj,
                );
                return;
            }
        }
        Self::CheckRehashability(this, obj.internal_op_deref_const_34859());
        // Object has not yet been serialized.  Serialize it here.
        let mut serializer =
            Serializer_ObjectSerializer::new(this as *mut Serializer, obj, &raw mut (*this).base.sink_);
        let _serializer = rt::guard(&raw mut serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
        if IsJSApiWrapperObject_InstanceType(instance_type) {
            Self::SerializeApiWrapperFields(
                this,
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    HeapObject,
                    JSObject,
                >(
                    obj, SourceLocation::CurrentIfDebug()
                )),
            );
        }
    }

    pub unsafe fn ShouldBeInTheStartupObjectCache(this: *mut Self, o: Tagged_HeapObject) -> bool {
        // We can't allow scripts to be part of the context snapshot because they
        // contain a unique ID, and deserializing several context snapshots containing
        // script would cause dupes.
        IsName_Tagged_HeapObject(o)
            || IsScript_Tagged_HeapObject(o)
            || IsSharedFunctionInfo_Tagged_HeapObject(o)
            || IsHeapNumber_Tagged_HeapObject(o)
            || IsCode_Tagged_HeapObject(o)
            || IsInstructionStream(o)
            || IsScopeInfo_Tagged_HeapObject(o)
            || IsAccessorInfo_Tagged_HeapObject(o)
            || IsInterceptorInfo(o)
            || IsTemplateInfo_Tagged_HeapObject(o)
            || IsClassPositions_Tagged_HeapObject(o)
            || HeapObject::map(o.op_arrow()).base.base.op_eq::<1>(
                ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer))
                    .fixed_cow_array_map()
                    .base
                    .base
                    .base,
            )
    }
}

pub unsafe fn DataIsEmpty(data: StartupData) -> bool { data.raw_size == 0 }

impl ContextSerializer {
    /// For JS API wrapper objects we serialize embedder-controled data for each
    /// object.
    pub unsafe fn SerializeApiWrapperFields(this: *mut Self, js_object: DirectHandle<JSObject>) {
        let cpp_heap_pointer = CppHeapObjectWrapper::new(js_object.internal_op_deref_const_6bcd5())
            .GetCppHeapWrappable(
                IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                kAnyCppHeapPointer,
            );
        let callback_data = &raw const (*this).serialize_embedder_fields_.api_wrapper_callback;
        if (*callback_data).callback.is_none() && cpp_heap_pointer.is_null() {
            // No need to serialize anything as empty handles or handles pointing to
            // null objects will be preserved.
            return;
        }
        let data: StartupData = rt::known((*callback_data).callback)(
            rt::same_bytes(Utils::ToLocal_DirectHandle_JSObject(js_object)),
            cpp_heap_pointer,
            (*callback_data).data,
        );
        if DataIsEmpty(data) {
            return;
        }
        let reference = SerializerReferenceMap::LookupReference(
            Serializer::reference_map(this as *mut Serializer),
            js_object.internal_op_deref_const_6bcd5().base,
        );
        SnapshotByteSink::Put(
            &raw mut (*this).api_wrapper_sink_,
            SerializerDeserializer::kNewObject,
            c"api wrapper field holder".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).api_wrapper_sink_,
            (*reference).back_ref_index(),
            c"BackRefIndex".as_ptr(),
        );
        SnapshotByteSink::PutUint30(
            &raw mut (*this).api_wrapper_sink_,
            data.raw_size as u32,
            c"api wrapper raw field data size".as_ptr(),
        );
        SnapshotByteSink::PutRaw(
            &raw mut (*this).api_wrapper_sink_,
            data.data as *const u8,
            data.raw_size as usize,
            c"api wrapper raw field data".as_ptr(),
        );
    }

    pub unsafe fn SerializeObjectWithEmbedderFields_0b07(
        this: *mut Self,
        data_holder: Handle<EmbedderDataArray>,
        embedder_fields_count: i32,
        wrapper: Option<unsafe fn(i32, bool, SerializeContextDataCallback, usize) -> StartupData>,
        user_callback: SerializeContextDataCallback,
        api_obj: Local<crate::include::v8_context::Context>,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _cmp = CmpGTImpl_i32_i32(embedder_fields_count, 0);
        rt::check!(_cmp, V8_Fatal, c"embedder_fields_count > 0");
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, Serializer::isolate(this as *const Serializer));
        let _no_js = rt::guard(no_js);
        rt::local!(no_compile, DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(no_compile, Serializer::isolate(this as *const Serializer));
        let _no_compile = rt::guard(no_compile);
        let mut raw_obj = data_holder.internal_op_deref_const_a21ff();
        let mut original_embedder_values = vector_ElementOfImplCorpusType::new();
        let _original_embedder_values = rt::guard(&raw mut original_embedder_values);
        let mut serialized_data = vector_StartupData::new();
        let _serialized_data = rt::guard(&raw mut serialized_data);
        let mut should_clear_slot = vector_bool::new();
        let _should_clear_slot = rt::guard(&raw mut should_clear_slot);
        // 1) Iterate embedder fields. Hold onto the original value of the fields.
        //    Ignore references to heap objects since these are to be handled by the
        //    serializer. For aligned pointers, call the serialize callback. Hold
        //    onto the result.
        for i in 0..embedder_fields_count {
            let mut slot = EmbedderDataSlot::new_Tagged_EmbedderDataArray(raw_obj, i);
            vector_ElementOfImplCorpusType::emplace_back_usize_ref_1091(
                &raw mut original_embedder_values,
                slot.load_raw(
                    IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    no_gc,
                ),
            );
            let object = slot.load_tagged();
            if IsHeapObject(object) {
                vector_StartupData::__Cr_push_back_T_780bf(
                    &raw mut serialized_data,
                    StartupData { data: std::ptr::null::<i8>(), raw_size: 0 },
                );
                vector_bool::push_back(&raw mut should_clear_slot, &false);
            } else {
                let data: StartupData = rt::known(wrapper)(
                    i,
                    object.base.op_eq::<1>(Smi::zero().base),
                    user_callback,
                    rt::same_bytes(api_obj),
                );
                vector_StartupData::__Cr_push_back_T_7444b(&raw mut serialized_data, data);
                let clear_slot =
                    !DataIsEmpty(data) || EmbedderDataSlot::MustClearDuringSerialization(&raw mut slot, no_gc);
                vector_bool::push_back(&raw mut should_clear_slot, &raw const clear_slot);
            }
        }
        // 2) Prevent embedder fields that are not V8 objects from ending up in the
        //    blob.  This is done separately to step 1 so as to not interleave with
        //    embedder callbacks.
        for i in 0..embedder_fields_count {
            if vector_bool::op_index(&raw mut should_clear_slot, i as usize).to_bool() {
                EmbedderDataSlot::store_raw(
                    &mut EmbedderDataSlot::new_Tagged_EmbedderDataArray(raw_obj, i),
                    IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    kNullAddress,
                    no_gc,
                );
            }
        }
        // 3) Serialize the object. References from embedder fields to heap objects or
        //    smis are serialized regularly.
        Serializer_ObjectSerializer::Serialize(
            &mut rt::scoped(Serializer_ObjectSerializer::new(
                this as *mut Serializer,
                Handle::<HeapObject>::new_T_172::<EmbedderDataArray>(data_holder),
                &raw mut (*this).base.sink_,
            ))
            .0,
            serializer_deserializer_slot_type::kAnySlot,
        );
        // Reload raw pointer.
        raw_obj = data_holder.internal_op_deref_const_a21ff();
        // 4) Obtain back reference for the serialized object.
        let reference =
            SerializerReferenceMap::LookupReference(Serializer::reference_map(this as *mut Serializer), raw_obj.base);
        // 5) Write data returned by the embedder callbacks into a separate sink,
        //    headed by the back reference. Restore the original embedder fields.
        for i in 0..embedder_fields_count {
            let data = *vector_StartupData::op_index(&raw mut serialized_data, i as usize);
            if !vector_bool::op_index(&raw mut should_clear_slot, i as usize).to_bool() {
                continue;
            }
            // Restore original values from cleared fields.
            EmbedderDataSlot::store_raw(
                &mut EmbedderDataSlot::new_Tagged_EmbedderDataArray(raw_obj, i),
                IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                *vector_ElementOfImplCorpusType::op_index(&raw mut original_embedder_values, i as usize),
                no_gc,
            );
            if DataIsEmpty(data) {
                continue;
            }
            SnapshotByteSink::Put(
                &raw mut (*this).embedder_fields_sink_,
                SerializerDeserializer::kNewObject,
                c"embedder field holder".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                (*reference).back_ref_index(),
                c"BackRefIndex".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                i as u32,
                c"embedder field index".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                data.raw_size as u32,
                c"embedder fields data size".as_ptr(),
            );
            SnapshotByteSink::PutRaw(
                &raw mut (*this).embedder_fields_sink_,
                data.data as *const u8,
                data.raw_size as usize,
                c"embedder fields data".as_ptr(),
            );
            if !(data.data as *mut i8).is_null() {
                rt::operator_delete(data.data as *mut rt::c_void);
            }
        }
        // 6) The content of the separate sink is appended eventually to the default
        //    sink. The ensures that during deserialization, we call the deserializer
        //    callback at the end, and can guarantee that the deserialized objects are
        //    in a consistent state. See ContextSerializer::Serialize.
    }

    pub unsafe fn SerializeObjectWithEmbedderFields_JSObject_fn_f652(
        this: *mut Self,
        data_holder: Handle<JSObject>,
        embedder_fields_count: i32,
        wrapper: Option<unsafe fn(i32, bool, SerializeInternalFieldsCallback, usize) -> StartupData>,
        user_callback: SerializeInternalFieldsCallback,
        api_obj: Local<Object>,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _cmp = CmpGTImpl_i32_i32(embedder_fields_count, 0);
        rt::check!(_cmp, V8_Fatal, c"embedder_fields_count > 0");
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, Serializer::isolate(this as *const Serializer));
        let _no_js = rt::guard(no_js);
        rt::local!(no_compile, DisallowCompilation);
        DisallowCompilation::ctor_Isolate_ptr(no_compile, Serializer::isolate(this as *const Serializer));
        let _no_compile = rt::guard(no_compile);
        let mut raw_obj = data_holder.internal_op_deref_const_a21ff();
        let mut original_embedder_values = vector_ElementOfImplCorpusType::new();
        let _original_embedder_values = rt::guard(&raw mut original_embedder_values);
        let mut serialized_data = vector_StartupData::new();
        let _serialized_data = rt::guard(&raw mut serialized_data);
        let mut should_clear_slot = vector_bool::new();
        let _should_clear_slot = rt::guard(&raw mut should_clear_slot);
        // 1) Iterate embedder fields. Hold onto the original value of the fields.
        //    Ignore references to heap objects since these are to be handled by the
        //    serializer. For aligned pointers, call the serialize callback. Hold
        //    onto the result.
        for i in 0..embedder_fields_count {
            let mut slot = EmbedderDataSlot::new(raw_obj, i);
            vector_ElementOfImplCorpusType::emplace_back_usize_ref_1091(
                &raw mut original_embedder_values,
                slot.load_raw(
                    IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    no_gc,
                ),
            );
            let object = slot.load_tagged();
            if IsHeapObject(object) {
                vector_StartupData::__Cr_push_back_T_780bf(
                    &raw mut serialized_data,
                    StartupData { data: std::ptr::null::<i8>(), raw_size: 0 },
                );
                vector_bool::push_back(&raw mut should_clear_slot, &false);
            } else {
                let data: StartupData = rt::known(wrapper)(
                    i,
                    object.base.op_eq::<1>(Smi::zero().base),
                    user_callback,
                    rt::same_bytes(api_obj),
                );
                vector_StartupData::__Cr_push_back_T_7444b(&raw mut serialized_data, data);
                let clear_slot =
                    !DataIsEmpty(data) || EmbedderDataSlot::MustClearDuringSerialization(&raw mut slot, no_gc);
                vector_bool::push_back(&raw mut should_clear_slot, &raw const clear_slot);
            }
        }
        // 2) Prevent embedder fields that are not V8 objects from ending up in the
        //    blob.  This is done separately to step 1 so as to not interleave with
        //    embedder callbacks.
        for i in 0..embedder_fields_count {
            if vector_bool::op_index(&raw mut should_clear_slot, i as usize).to_bool() {
                EmbedderDataSlot::store_raw(
                    &mut EmbedderDataSlot::new(raw_obj, i),
                    IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    kNullAddress,
                    no_gc,
                );
            }
        }
        // 3) Serialize the object. References from embedder fields to heap objects or
        //    smis are serialized regularly.
        Serializer_ObjectSerializer::Serialize(
            &mut rt::scoped(Serializer_ObjectSerializer::new(
                this as *mut Serializer,
                Handle::<HeapObject>::new_T_172::<JSObject>(data_holder),
                &raw mut (*this).base.sink_,
            ))
            .0,
            serializer_deserializer_slot_type::kAnySlot,
        );
        // Reload raw pointer.
        raw_obj = data_holder.internal_op_deref_const_a21ff();
        // 4) Obtain back reference for the serialized object.
        let reference =
            SerializerReferenceMap::LookupReference(Serializer::reference_map(this as *mut Serializer), raw_obj.base);
        // 5) Write data returned by the embedder callbacks into a separate sink,
        //    headed by the back reference. Restore the original embedder fields.
        for i in 0..embedder_fields_count {
            let data = *vector_StartupData::op_index(&raw mut serialized_data, i as usize);
            if !vector_bool::op_index(&raw mut should_clear_slot, i as usize).to_bool() {
                continue;
            }
            // Restore original values from cleared fields.
            EmbedderDataSlot::store_raw(
                &mut EmbedderDataSlot::new(raw_obj, i),
                IsolateForPointerCompression::new_Isolate(Serializer::isolate(this as *const Serializer)),
                *vector_ElementOfImplCorpusType::op_index(&raw mut original_embedder_values, i as usize),
                no_gc,
            );
            if DataIsEmpty(data) {
                continue;
            }
            SnapshotByteSink::Put(
                &raw mut (*this).embedder_fields_sink_,
                SerializerDeserializer::kNewObject,
                c"embedder field holder".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                (*reference).back_ref_index(),
                c"BackRefIndex".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                i as u32,
                c"embedder field index".as_ptr(),
            );
            SnapshotByteSink::PutUint30(
                &raw mut (*this).embedder_fields_sink_,
                data.raw_size as u32,
                c"embedder fields data size".as_ptr(),
            );
            SnapshotByteSink::PutRaw(
                &raw mut (*this).embedder_fields_sink_,
                data.data as *const u8,
                data.raw_size as usize,
                c"embedder fields data".as_ptr(),
            );
            if !(data.data as *mut i8).is_null() {
                rt::operator_delete(data.data as *mut rt::c_void);
            }
        }
        // 6) The content of the separate sink is appended eventually to the default
        //    sink. The ensures that during deserialization, we call the deserializer
        //    callback at the end, and can guarantee that the deserialized objects are
        //    in a consistent state. See ContextSerializer::Serialize.
    }

    pub unsafe fn CheckRehashability(this: *mut Self, obj: Tagged_HeapObject) {
        if !(*this).can_be_rehashed_ {
            return;
        }
        if !HeapObject::NeedsRehashing(obj.op_arrow()) {
            return;
        }
        if HeapObject::CanBeRehashed(obj.op_arrow()) {
            return;
        }
        (*this).can_be_rehashed_ = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSerializer {
    pub base: Serializer,
    pub startup_serializer_: *mut StartupSerializer,
    pub serialize_embedder_fields_: SerializeEmbedderFieldsCallback,
    /// Indicates whether we only serialized hash tables that we can rehash.
    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub can_be_rehashed_: bool,
    pub context_: internal_Tagged_c3d49<Context, Tagged_HeapObject>,
    /// Used to store serialized data for embedder fields.
    pub embedder_fields_sink_: SnapshotByteSink,
    /// Used to store serialized data for API wrappers.
    pub api_wrapper_sink_: SnapshotByteSink,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextSerializer_vtable {
    pub destroy: unsafe fn(*mut ContextSerializer),
    pub delete: unsafe fn(*mut ContextSerializer),
    pub VisitRootPointers: unsafe fn(*mut ContextSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ContextSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ContextSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ContextSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut ContextSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ContextSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut ContextSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut ContextSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut ContextSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const ContextSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut ContextSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut ContextSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for ContextSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextSerializer) { ContextSerializer::dtor(this) }
}

pub static ContextSerializer_VTABLE: rt::Const<(rt::VTable<ContextSerializer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ContextSerializer_vtable {
            destroy: ContextSerializer::dtor,
            delete: |p0| unsafe {
                ContextSerializer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                Serializer::VisitRootPointers(p0 as *mut Serializer, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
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
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
            SerializeDeferredObject: |p0, p1| unsafe {
                Serializer::SerializeDeferredObject(p0 as *mut Serializer, rt::same_bytes(p1))
            },
            SerializeObjectImpl: |p0, p1, p2| unsafe {
                ContextSerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2)
            },
            MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
            SerializeSlicedStringsAsSequentialStrings: |p0| unsafe {
                Serializer::SerializeSlicedStringsAsSequentialStrings(p0 as *const Serializer)
            },
            trusted_serializer: |p0| unsafe { Serializer::trusted_serializer(p0 as *mut Serializer) },
            SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
                Serializer::SerializeTrustedExternalReference(p0 as *mut Serializer, rt::same_bytes(p1), p2)
            },
        },
    },));

impl ContextSerializer {
    #[inline]
    pub unsafe fn can_be_rehashed(this: *const Self) -> bool { (*this).can_be_rehashed_ }
}
