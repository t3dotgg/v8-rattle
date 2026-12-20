// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h

use crate::instance_types;
use crate::imports::{SHA256_Final, SHA256_Init, SHA256_Update, stdout};
use crate::include::v8_internal::{ExternalPointerTag, MB, kNullAddress};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_vtable, TracingController_vtable,
};
use crate::include::v8_script::{ScriptCompiler_CachedData, ScriptCompiler_CachedData_CompatibilityCheckResult};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_Handle_Script, vector_JsType};
use crate::lib::array::{__Cr_array_b7f31, op_eq};
use crate::lib::openssl::sha2::sha256_state_st;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::bit_field::{
    BitField_bool_29_1, BitField_bool_30_1, BitField_u32_0_29, base_kShift_185f4, base_kShift_445f6, base_kShift_ef6c2,
};
use crate::src::base::container_utils::contains_dc55;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::memory::WriteLittleEndianValue_usize;
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_usize, checked_cast_usize_CheckOnFailure_i32,
};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::baseline::baseline::CanCompileWithBaseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compiler::SetScriptFieldsFromDetails;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder_Value;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    CachedTieringDecision, GarbageCollector, allocation_type, cached_tiering_decision, kAcquireLoad, kMaxInt,
    kPointerAlignment, kPointerAlignmentMask, kUInt32Size, thread_kind,
};
use crate::src::copies::base::logging::CmpLEImpl_u32_i32;
use crate::src::copies::base::macros::{IsAligned_i32_isize, IsAligned_isize_isize, IsAligned_usize_isize};
use crate::src::copies::lib::__algorithm::copy_n::copy_n_const_u8_ptr_i32_u8_ptr_0;
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_u32_i32;
use crate::src::copies::lib::array::array_ExternalPointerTag_0;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, v8_flags};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_LocalHeap_ptr, internal_direct_handle_T_Isolate_ptr_140_6c2a3,
    internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    OutsideSandboxCast_InterpreterData_a42c, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, IsInterpreterData_Tagged_HeapObject, IsString};
use crate::src::objects::instance_type::{
    IsContext_InstanceType, IsInstructionStream_InstanceType, IsJSFunction_InstanceType, IsJSGlobalObject_InstanceType,
    IsJSGlobalProxy_InstanceType, IsMap_InstanceType, IsScopeInfo_InstanceType, IsScript_InstanceType,
    IsSharedFunctionInfo_InstanceType,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::{
    InterpreterData, IsCompiledScope, SharedFunctionInfo, SharedFunctionInfo_ScriptIterator,
};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::string::{InternalizedString, SharedStringAccessGuardIfNeeded, String_, String__FlatContent};
use crate::src::objects::tagged::{Tagged_5761, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::object_deserializer::{ObjectDeserializer, OffThreadObjectDeserializer};
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{Serializer, Serializer_ObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer, SerializerDeserializer_SlotType, serializer_deserializer_slot_type,
};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::snapshot_utils::Checksum;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::allocation::{GetPlatformPageAllocator, NewArray, VirtualMemory, internal_DeleteArray_T_63_a7703};
use crate::src::utils::memcopy::CopyBytes;
use crate::src::utils::sha_256::kSizeOfSha256Digest;
use crate::src::utils::utils::PrintF;
use crate::src::utils::version::Version;
use rt::offset_of;

impl AlignedCachedData {
    // OpenSSL 3.0+ deprecates the low-level SHA256_Init/Update/Final API, which
    // remains the standard streaming SHA-256 interface in BoringSSL. Suppress the
    // deprecation warning when building against OpenSSL (e.g. in Node.js).

    pub unsafe fn ctor(this: *mut Self, data: *const u8, length: i32) {
        (*this).bits = 0;
        (*this).data_ = data;
        (*this).length_ = length;
        if !IsAligned_isize_isize(data as usize as isize, kPointerAlignment) {
            let copy = NewArray::<u8>(length as usize);
            CopyBytes::<u8>(copy, data, length as usize);
            (*this).data_ = copy;
            Self::AcquireDataOwnership(this);
        }
    }
}

impl GuardedCodeCacheForTesting {
    pub unsafe fn ctor(this: *mut Self, data: *const u8, length: i32) {
        VirtualMemory::ctor(&raw mut (*this).memory_);
        (*this).guard_page_ = kNullAddress;
        (*this).data_ = base_Vector_d161b::<u8>::new();
        let page_allocator = GetPlatformPageAllocator();
        let page_size: usize =
            ((**(page_allocator as *const *const PageAllocator_vtable)).AllocatePageSize)(page_allocator);
        let data_size = RoundUp_usize(checked_cast_usize_CheckOnFailure_i32(length), page_size as isize);
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_PageAllocator_ptr(
                t_1.p(),
                page_allocator,
                data_size.wrapping_add(page_size),
                PageAllocator_AllocationHint::new(),
                page_size,
                PageAllocator::kNoAccess,
            );
            VirtualMemory::op_assign(&raw mut (*this).memory_, t_1.live());
        }
        rt::check!(VirtualMemory::IsReserved(&raw const (*this).memory_), V8_Fatal, c"memory_.IsReserved()");
        rt::check!(
            VirtualMemory::SetPermissions(
                &raw mut (*this).memory_,
                VirtualMemory::address(&raw const (*this).memory_),
                data_size,
                PageAllocator::kReadWrite
            ),
            V8_Fatal,
            c"memory_.SetPermissions(memory_.address(), data_size, PageAllocator::kReadWrite)"
        );
        (*this).guard_page_ = VirtualMemory::address(&raw const (*this).memory_).wrapping_add(data_size);
        // Code cache sizes are pointer-aligned, so AlignedCachedData uses the copy as
        // is.
        rt::check!(IsAligned_i32_isize(length, kPointerAlignment), V8_Fatal, c"IsAligned(length, kPointerAlignment)");
        let copy = (*this).guard_page_.wrapping_sub(length as usize) as *mut u8;
        copy_n_const_u8_ptr_i32_u8_ptr_0(data, length, copy);
        (*this).data_ = base_VectorOf_T_usize_249_a1b3f::<u8>(copy, length as usize).to_Vector_const_u8_u8();
    }

    pub unsafe fn dtor(this: *mut Self) { VirtualMemory::dtor(&raw mut (*this).memory_); }
}

impl CodeSerializer {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, source_hash: SerializedCodeData_SourceHash) {
        Serializer::ctor(this as *mut Serializer, isolate, Snapshot::kDefaultSerializerFlags);
        *(this as *mut *const rt::Table) = &raw const CodeSerializer_VTABLE.0.0.slots as *const rt::Table;
        (*this).source_hash_ = source_hash;
        TrustedSectionSerializer::ctor(&raw mut (*this).trusted_serializer_, isolate, this as *mut Serializer);
    }

    pub unsafe fn Serialize(isolate: *mut Isolate, info: Handle<SharedFunctionInfo>) -> *mut ScriptCompiler_CachedData {
        rt::local!(histogram_timer, NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            histogram_timer,
            Counters::compile_serialize(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(histogram_timer);
        let mut trace_event_unique_category_group_enabled101 =
            Acquire_Load_isize(CodeSerializer_Serialize_trace_event_unique_atomic101.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled101.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled101 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.compile".as_ptr()
            );
            Release_Store_isize(
                CodeSerializer_Serialize_trace_event_unique_atomic101.p(),
                trace_event_unique_category_group_enabled101 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer101 = ScopedTracer::new();
        let _trace_event_unique_tracer101 = rt::guard(&raw mut trace_event_unique_tracer101);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled101 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled101,
                c"V8.CompileSerialize".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer101,
                trace_event_unique_category_group_enabled101,
                c"V8.CompileSerialize".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(info.internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c"[Serializing from".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr(
                Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                *stdout.p(),
            );
            PrintF(c"]\n".as_ptr(), rt::va!());
        }
        // Serialize code object.
        let source = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if Script::is_wrapped(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            wrapped_arguments = DirectHandle::<FixedArray>::internal_new_T_Isolate_ptr_439a9(
                Script::wrapped_arguments(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::local!(cs, Self);
        Self::ctor(cs, isolate, {
            rt::local!(v_2, SerializedCodeData_SourceHash);
            SerializedCodeData_SourceHash::ctor_DirectHandle_String_(
                v_2,
                source,
                wrapped_arguments,
                Script::origin_options(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                isolate,
            );
            *v_2
        });
        let _cs = rt::guard(cs);
        SerializerReferenceMap::AddAttachedReference(
            Serializer::reference_map(cs as *mut Serializer),
            source.internal_op_deref_const_6bcd5().base,
        );
        let cached_data = Self::SerializeSharedFunctionInfo(cs, info);
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            PrintF(c"[Serializing to %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        let result = rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
        ScriptCompiler_CachedData::ctor(
            result,
            AlignedCachedData::data(cached_data),
            AlignedCachedData::length(cached_data),
            ScriptCompiler_CachedData::BufferOwned,
        );
        AlignedCachedData::ReleaseDataOwnership(cached_data);
        if !cached_data.is_null() {
            AlignedCachedData::dtor(cached_data);
            rt::operator_delete(cached_data as *mut rt::c_void);
        }
        result
    }
}

pub static CodeSerializer_Serialize_trace_event_unique_atomic101: rt::Global<isize> = rt::Global::new(0);

impl CodeSerializer {
    pub unsafe fn SerializeSharedFunctionInfo(
        this: *mut Self,
        info: Handle<SharedFunctionInfo>,
    ) -> *mut AlignedCachedData {
        if !Isolate::requires_bytecode_for_code_coverage(Serializer::isolate(this as *const Serializer)) {
            RootVisitor::VisitRootPointer(
                this as *mut RootVisitor,
                root::kHandleScope,
                std::ptr::null::<i8>(),
                FullObjectSlot::new_usize_ptr(info.base.location()),
            );
            Serializer::SerializeDeferredObjects(this as *mut Serializer);
            TrustedSectionSerializer::SerializeExports(&raw mut (*this).trusted_serializer_);
            TrustedSectionSerializer::FinishSection(&raw mut (*this).trusted_serializer_);
            Serializer::FinishUntrustedSection(this as *mut Serializer);
        }
        rt::local!(data, SerializedCodeData);
        SerializedCodeData::ctor_vector_u8_ptr(
            data,
            Serializer::Payload(this as *const Serializer),
            TrustedSectionSerializer::ExternalReferencesPayload(&raw const (*this).trusted_serializer_),
            Serializer::Payload(&raw const (*this).trusted_serializer_.base),
            this,
        );
        let _data = rt::guard(data);
        SerializedCodeData::GetScriptData(data)
    }

    pub unsafe fn SerializeTrustedExternalReference(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
        tag: ExternalPointerTag,
    ) -> bool {
        // The tag is read from the external pointer table entry that an in-sandbox
        // object refers to, so it can be the tag of any entry.
        rt::check!(
            contains_dc55(*CodeSerializer_kSerializableExternalPointerTags.p(), &raw const tag),
            V8_Fatal,
            c"base::contains(kSerializableExternalPointerTags, tag)"
        );
        Serializer::SerializeTrustedExternalReference(this as *mut Serializer, reference, tag)
    }

    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        mut obj: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        // NOTE(mmarchini): If we try to serialize an InterpreterData our process
        // will crash since it stores a code object. Instead, we serialize the
        // bytecode array stored within the InterpreterData, which is the important
        // information. On deserialization we'll create our code objects again, if
        // --interpreted-frames-native-stack is on. See v8:9122 for more context
        if Isolate::interpreted_frames_native_stack(Serializer::isolate(this as *const Serializer))
            && IsInterpreterData_Tagged_HeapObject(obj.internal_op_deref_const_34859())
        {
            obj = Handle::<HeapObject>::new_T_172::<BytecodeArray>(internal_handle_T_Isolate_ptr_72_3c72b::<
                BytecodeArray,
            >(
                InterpreterData::bytecode_array(
                    OutsideSandboxCast_InterpreterData_a42c(obj, SourceLocation::CurrentIfDebug())
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                ),
                Serializer::isolate(this as *const Serializer),
            ));
        }
        let raw = obj.internal_op_deref_const_34859();
        if Serializer::SerializeTrustedExport(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::SerializeRoot(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::SerializeReadOnlyObjectReference(this as *mut Serializer, raw, &raw mut (*this).base.sink_) {
            return;
        }
        if Serializer::SerializeBackReference(this as *mut Serializer, raw) {
            return;
        }
        let instance_type = Map::instance_type(HeapObject::map(raw.op_arrow()).op_arrow());
        rt::check!(
            !IsInstructionStream_InstanceType(instance_type),
            V8_Fatal,
            c"!InstanceTypeChecker::IsInstructionStream(instance_type)"
        );
        // Past this point we should not see any (context-specific) maps anymore.
        rt::check!(!IsMap_InstanceType(instance_type), V8_Fatal, c"!InstanceTypeChecker::IsMap(instance_type)");
        // There should be no references to the global object embedded.
        rt::check!(!IsJSGlobalProxy_InstanceType(instance_type) && !IsJSGlobalObject_InstanceType(instance_type), V8_Fatal, c"!InstanceTypeChecker::IsJSGlobalProxy(instance_type) && !InstanceTypeChecker::IsJSGlobalObject(instance_type)");
        // Embedded FixedArrays that need rehashing must support rehashing.
        rt::check!(
            !HeapObject::NeedsRehashing(obj.internal_op_arrow_const_3ce6b().op_arrow())
                || HeapObject::CanBeRehashed(obj.internal_op_arrow_const_3ce6b().op_arrow()),
            V8_Fatal,
            c"obj->NeedsRehashing() implies obj->CanBeRehashed()"
        );
        // We expect no instantiated function objects or contexts.
        rt::check!(
            !IsJSFunction_InstanceType(instance_type) && !IsContext_InstanceType(instance_type),
            V8_Fatal,
            c"!InstanceTypeChecker::IsJSFunction(instance_type) && !InstanceTypeChecker::IsContext(instance_type)"
        );
        Self::SerializeGeneric(this, obj, slot_type);
    }

    pub unsafe fn SerializeDeferredObject(this: *mut Self, obj: Handle<HeapObject>) {
        Self::SerializeGeneric(this, obj, serializer_deserializer_slot_type::kAnySlot);
    }

    pub unsafe fn SerializeGeneric(
        this: *mut Self,
        heap_object: Handle<HeapObject>,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer));
        let instance_type =
            Map::instance_type(HeapObject::map(heap_object.internal_op_arrow_const_3ce6b().op_arrow()).op_arrow());
        if IsScript_InstanceType(instance_type) {
            let script_obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                heap_object.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            );
            // We don't want to serialize host options to avoid serializing
            // unnecessary object graph.
            let host_options = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<FixedArray>(
                Script::host_defined_options(script_obj.op_arrow()),
                Serializer::isolate(this as *const Serializer),
            );
            Script::set_host_defined_options(
                script_obj.op_arrow(),
                <internal_Tagged_c3d49<FixedArray>>::internal_new_T_768_ad19d::<FixedArray>(roots.empty_fixed_array()),
                UPDATE_WRITE_BARRIER,
            );
            {
                let mut serializer =
                    Serializer_ObjectSerializer::new(this as *mut Serializer, heap_object, &raw mut (*this).base.sink_);
                let _serializer = rt::guard(&raw mut serializer);
                Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
            }
            let script_obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                heap_object.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            );
            Script::set_host_defined_options(
                script_obj.op_arrow(),
                host_options.internal_op_deref_const_6bcd5(),
                UPDATE_WRITE_BARRIER,
            );
            return;
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let mut debug_info = DirectHandle::<DebugInfo>::new();
            let mut cached_tiering_decision: CachedTieringDecision = 0;
            let mut restore_bytecode = false;
            let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                heap_object.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            );
            let mut maybe_debug_info =
                SharedFunctionInfo::TryGetDebugInfo(sfi.op_arrow(), Serializer::isolate(this as *const Serializer));
            if maybe_debug_info.__Cr_to_bool_const_b2e93() {
                debug_info = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<DebugInfo>(
                    *__Cr_optional_15d95::<internal_Tagged_c3d49<DebugInfo>>::__Cr_value_f7c19(
                        &raw mut maybe_debug_info,
                    ),
                    Serializer::isolate(this as *const Serializer),
                );
                // Clear debug info.
                if DebugInfo::HasInstrumentedBytecodeArray(
                    debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ) {
                    restore_bytecode = true;
                    SharedFunctionInfo::SetActiveBytecodeArray(
                        sfi.op_arrow(),
                        DebugInfo::OriginalBytecodeArray(
                            debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                            Serializer::isolate(this as *const Serializer),
                        ),
                        IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                    );
                }
            }
            if (*v8_flags.p()).profile_guided_optimization.to_bool() {
                cached_tiering_decision = SharedFunctionInfo::cached_tiering_decision(sfi.op_arrow());
                if cached_tiering_decision > cached_tiering_decision::kEarlySparkplug {
                    SharedFunctionInfo::set_cached_tiering_decision(
                        sfi.op_arrow(),
                        cached_tiering_decision::kEarlySparkplug,
                    );
                }
            }
            {
                let mut serializer =
                    Serializer_ObjectSerializer::new(this as *mut Serializer, heap_object, &raw mut (*this).base.sink_);
                let _serializer_2 = rt::guard(&raw mut serializer);
                Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
            }
            let sfi = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                heap_object.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            );
            if restore_bytecode {
                SharedFunctionInfo::SetActiveBytecodeArray(
                    sfi.op_arrow(),
                    DebugInfo::debug_bytecode_array(debug_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    IsolateForSandbox::new_Isolate(Serializer::isolate(this as *const Serializer)),
                );
            }
            if (*v8_flags.p()).profile_guided_optimization.to_bool()
                && cached_tiering_decision > cached_tiering_decision::kEarlySparkplug
            {
                SharedFunctionInfo::set_cached_tiering_decision(sfi.op_arrow(), cached_tiering_decision);
            }
            return;
        } else if IsScopeInfo_InstanceType(instance_type) {
            // TODO(ishell): define a dedicated instance type for DependentCode and
            // serialize DependentCode objects as an empty_dependent_code instead
            // of customizing ScopeInfo serialization.
            const { assert!(instance_types::DEPENDENT_CODE_TYPE as i32 == instance_types::WEAK_ARRAY_LIST_TYPE as i32) };
            let scope_info = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, ScopeInfo>(
                heap_object,
                SourceLocation::CurrentIfDebug(),
            );
            let mut dependent_code = DirectHandle::<DependentCode>::new();
            let mut restore_dependent_code = false;
            if ScopeInfo::SloppyEvalCanExtendVars(scope_info.internal_op_arrow_const_e867b().op_arrow()) {
                // If |scope_info| has a dependent code field, serialize it as an empty
                // dependent code in order to avoid accidental serialization of optimized
                // code.
                let empty_dependent_code = DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(
                    Serializer::isolate(this as *const Serializer),
                ));
                if ScopeInfo::dependent_code(scope_info.internal_op_arrow_const_e867b().op_arrow())
                    .base
                    .base
                    .op_ne::<1>(empty_dependent_code.base.base)
                {
                    dependent_code = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<DependentCode>(
                        ScopeInfo::dependent_code(scope_info.internal_op_arrow_const_e867b().op_arrow()),
                        Serializer::isolate(this as *const Serializer),
                    );
                    restore_dependent_code = true;
                    ScopeInfo::set_dependent_code(
                        scope_info.internal_op_arrow_const_e867b().op_arrow(),
                        empty_dependent_code,
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            {
                let mut serializer = Serializer_ObjectSerializer::new(
                    this as *mut Serializer,
                    Handle::<HeapObject>::new_T_172::<ScopeInfo>(scope_info),
                    &raw mut (*this).base.sink_,
                );
                let _serializer_3 = rt::guard(&raw mut serializer);
                Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
            }
            if restore_dependent_code {
                ScopeInfo::set_dependent_code(
                    scope_info.internal_op_arrow_const_e867b().op_arrow(),
                    dependent_code.internal_op_deref_const_6bcd5(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        // Object has not yet been serialized.  Serialize it here.
        let mut serializer =
            Serializer_ObjectSerializer::new(this as *mut Serializer, heap_object, &raw mut (*this).base.sink_);
        let _serializer_4 = rt::guard(&raw mut serializer);
        Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
    }
}

/// NOTE(mmarchini): when v8_flags.interpreted_frames_native_stack is on, we want
/// to create duplicates of InterpreterEntryTrampoline for the deserialized
/// functions, otherwise we'll call the builtin IET for those functions (which
/// is not what a user of this flag wants).
pub unsafe fn CreateInterpreterDataForDeserializedCode(
    isolate: *mut Isolate,
    result_sfi: DirectHandle<SharedFunctionInfo>,
    log_code_creation: bool,
) {
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(result_sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if log_code_creation {
        Script::InitLineEnds(isolate, script);
    }
    let mut name = <internal_Tagged_c3d49<String_>>::internal_new_T_768_ad19d::<InternalizedString>(
        ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
    );
    if IsString(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
        name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
            Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
    }
    let name_handle = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(name, isolate);
    rt::local!(iter, SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(iter, isolate, script.internal_op_deref_const_6bcd5());
    let mut shared_info = SharedFunctionInfo_ScriptIterator::Next(iter);
    while !shared_info.base.is_null() {
        'next: {
            let is_compiled = IsCompiledScope::new_Tagged_SharedFunctionInfo(shared_info, isolate);
            if !is_compiled.is_compiled() {
                break 'next;
            }
            let sfi = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(shared_info, isolate);
            let bytecode = DirectHandle::<BytecodeArray>::internal_new_T_Isolate_ptr_439a9(
                SharedFunctionInfo::GetBytecodeArray_Isolate(
                    sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                ),
                isolate,
            );
            let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
            let interpreter_data = Factory::NewInterpreterData(Isolate::factory(isolate), bytecode, code);
            if SharedFunctionInfo::HasBaselineCode(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                Code::set_bytecode_or_interpreter_data(
                    SharedFunctionInfo::baseline_code(
                        sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        kAcquireLoad,
                    )
                    .op_arrow(),
                    Tagged_5761::internal_new_T_674_418ab::<InterpreterData>(
                        interpreter_data.internal_op_deref_const_6bcd5(),
                    ),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::set_interpreter_data(
                    sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    isolate,
                    interpreter_data.internal_op_deref_const_6bcd5(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            if !log_code_creation {
                break 'next;
            }
            let abstract_code =
                internal_Cast_T_SourceLocation_520_cef79::<Code, AbstractCode>(code, SourceLocation::CurrentIfDebug());
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                SharedFunctionInfo::StartPosition(sfi.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &raw mut info,
                script_offset_flag::kWithOffset,
            );
            let line_num = info.line_start.wrapping_add(1);
            let column_num = info.line_end.wrapping_add(1);
            Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                Isolate::logger(isolate),
                log_event_listener_code_tag::kFunction,
                abstract_code,
                sfi,
                DirectHandle::<Name>::new_T_669::<String_>(name_handle),
                line_num,
                column_num,
            );
        }
        shared_info = SharedFunctionInfo_ScriptIterator::Next(iter);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressOffThreadDeserializeThread {
    pub base: ParkingThread,
    pub isolate_: *mut Isolate,
    pub cached_data_: *mut AlignedCachedData,
    pub off_thread_data_: OffThreadDeserializeData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressOffThreadDeserializeThread_vtable {
    pub destroy: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub delete: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub Run: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub Dispatch: unsafe fn(*mut StressOffThreadDeserializeThread),
}

impl rt::Destroy for StressOffThreadDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StressOffThreadDeserializeThread) { StressOffThreadDeserializeThread::dtor(this) }
}

pub static StressOffThreadDeserializeThread_VTABLE: rt::Const<(rt::VTable<StressOffThreadDeserializeThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StressOffThreadDeserializeThread_vtable {
            destroy: StressOffThreadDeserializeThread::dtor,
            delete: |p0| unsafe {
                StressOffThreadDeserializeThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: StressOffThreadDeserializeThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl StressOffThreadDeserializeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        OffThreadDeserializeData::dtor(&raw mut (*this).off_thread_data_);
        ParkingThread::dtor(this as *mut ParkingThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, cached_data: *mut AlignedCachedData) {
        ParkingThread::ctor(
            this as *mut ParkingThread,
            &Thread_Options::new_i8_ptr_i32(c"StressOffThreadDeserializeThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) =
            &raw const StressOffThreadDeserializeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).cached_data_ = cached_data;
        (*this).off_thread_data_ = OffThreadDeserializeData::new();
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(local_isolate));
        rt::local!(handle_scope, LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(handle_scope, local_isolate);
        let _handle_scope = rt::guard(handle_scope);
        CodeSerializer::StartDeserializeOffThread(
            local_isolate,
            (*this).cached_data_,
            &raw mut (*this).off_thread_data_,
        );
    }

    #[inline]
    pub unsafe fn Finalize(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        CodeSerializer::FinishOffThreadDeserialize(
            isolate,
            &raw mut (*this).off_thread_data_,
            (*this).cached_data_,
            source,
            script_details,
            std::ptr::null_mut::<BackgroundMergeTask>(),
        )
    }
}

pub unsafe fn FinalizeDeserialization(
    isolate: *mut Isolate,
    result: DirectHandle<SharedFunctionInfo>,
    timer: *const ElapsedTimer,
    script_details: *const ScriptDetails,
) {
    // Devtools can report time in this function as profiler overhead, since none
    // of the following tasks would need to happen normally.
    let mut trace_event_unique_category_group_enabled413 =
        Acquire_Load_isize(FinalizeDeserialization_trace_event_unique_atomic413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled413.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled413 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_1, c"disabled-by-default-v8.compile".as_ptr()
        );
        Release_Store_isize(
            FinalizeDeserialization_trace_event_unique_atomic413.p(),
            trace_event_unique_category_group_enabled413 as usize as isize,
        );
    }
    let mut trace_event_unique_tracer413 = ScopedTracer::new();
    let _trace_event_unique_tracer413 = rt::guard(&raw mut trace_event_unique_tracer413);
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled413 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        let h = AddTraceEvent(
            b'X' as i8,
            trace_event_unique_category_group_enabled413,
            c"V8.FinalizeDeserialization".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
        );
        ScopedTracer::Initialize(
            &raw mut trace_event_unique_tracer413,
            trace_event_unique_category_group_enabled413,
            c"V8.FinalizeDeserialization".as_ptr(),
            h,
        );
    }
    let log_code_creation = Isolate::IsLoggingCodeCreation(isolate);
    if Isolate::interpreted_frames_native_stack(isolate) {
        CreateInterpreterDataForDeserializedCode(isolate, result, log_code_creation);
    }
    let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
        internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Reset the script details, including host-defined options.
    let mut no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    SetScriptFieldsFromDetails(isolate, script.internal_op_deref_const_6bcd5(), script_details, &raw mut no_gc);
    let needs_source_positions = Isolate::NeedsSourcePositions(isolate);
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::InitLineEnds(isolate, script);
    }
    let name = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
        if IsString(Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow())) {
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            <internal_Tagged_c3d49<String_>>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
            )
        },
        isolate,
    );
    if (*v8_flags.p()).log_function_events.to_bool() {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::FunctionEvent(
                Isolate::v8_file_logger(isolate),
                c"deserialize".as_ptr(),
                Script::id(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(timer)),
                SharedFunctionInfo::StartPosition(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SharedFunctionInfo::EndPosition(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                name.internal_op_deref_const_6bcd5(),
            );
        }
    }
    rt::local!(iter, SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(iter, isolate, script.internal_op_deref_const_6bcd5());
    let mut info = SharedFunctionInfo_ScriptIterator::Next(iter);
    while !info.base.is_null() {
        'next: {
            if !SharedFunctionInfo::is_compiled(info.op_arrow()) {
                break 'next;
            }
            let shared_info = DirectHandle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_439a9(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared_info);
            }
            let mut pos_info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                SharedFunctionInfo::StartPosition(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                &raw mut pos_info,
                script_offset_flag::kWithOffset,
            );
            let line_num = pos_info.line.wrapping_add(1);
            let column_num = pos_info.column.wrapping_add(1);
            Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                Isolate::logger(isolate),
                if SharedFunctionInfo::is_toplevel(shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                    log_event_listener_code_tag::kScript
                } else {
                    log_event_listener_code_tag::kFunction
                },
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<AbstractCode>(
                    SharedFunctionInfo::abstract_code(
                        shared_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        isolate,
                    ),
                    isolate,
                ),
                shared_info,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                line_num,
                column_num,
            );
        }
        info = SharedFunctionInfo_ScriptIterator::Next(iter);
    }
}

/// Devtools can report time in this function as profiler overhead, since none
/// of the following tasks would need to happen normally.
pub static FinalizeDeserialization_trace_event_unique_atomic413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn BaselineBatchCompileIfSparkplugCompiled(isolate: *mut Isolate, script: internal_Tagged_c3d49<Script>) {
    // Here is main thread, we trigger early baseline compilation only in
    // concurrent sparkplug and baseline batch compilation mode which consumes
    // little main thread execution time.
    if (*v8_flags.p()).concurrent_sparkplug.to_bool() && (*v8_flags.p()).baseline_batch_compilation.to_bool() {
        rt::local!(iter, SharedFunctionInfo_ScriptIterator);
        SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(iter, isolate, script);
        let mut info = SharedFunctionInfo_ScriptIterator::Next(iter);
        while !info.base.is_null() {
            if SharedFunctionInfo::cached_tiering_decision(info.op_arrow()) != cached_tiering_decision::kPending
                && CanCompileWithBaseline(isolate, info)
            {
                BaselineBatchCompiler::EnqueueSFI(Isolate::baseline_batch_compiler(isolate), info);
            }
            info = SharedFunctionInfo_ScriptIterator::Next(iter);
        }
    }
}

pub unsafe fn ToString(result: ScriptCompiler_CachedData_CompatibilityCheckResult) -> *const i8 {
    match result {
        ScriptCompiler_CachedData::kSuccess => return c"success".as_ptr(),
        ScriptCompiler_CachedData::kMagicNumberMismatch => return c"magic number mismatch".as_ptr(),
        ScriptCompiler_CachedData::kVersionMismatch => return c"version mismatch".as_ptr(),
        ScriptCompiler_CachedData::kSourceMismatch => return c"source mismatch".as_ptr(),
        ScriptCompiler_CachedData::kFlagsMismatch => return c"flags mismatch".as_ptr(),
        ScriptCompiler_CachedData::kChecksumMismatch => return c"checksum mismatch".as_ptr(),
        ScriptCompiler_CachedData::kInvalidHeader => return c"invalid header".as_ptr(),
        ScriptCompiler_CachedData::kLengthMismatch => return c"length mismatch".as_ptr(),
        ScriptCompiler_CachedData::kReadOnlySnapshotChecksumMismatch => {
            return c"read-only snapshot checksum mismatch".as_ptr();
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl CodeSerializer {
    pub unsafe fn Deserialize(
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
        maybe_cached_script: MaybeDirectHandle<Script>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        if (*v8_flags.p()).stress_background_compile.to_bool() {
            rt::local!(thread, StressOffThreadDeserializeThread);
            StressOffThreadDeserializeThread::ctor(thread, isolate, cached_data);
            let _thread = rt::guard(thread);
            rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
            ParkingThread::ParkedJoin_LocalIsolate_ptr(
                thread as *mut ParkingThread,
                Isolate::main_thread_local_isolate(isolate),
            );
            return StressOffThreadDeserializeThread::Finalize(thread, isolate, source, script_details);
        }
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() || (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                (*script_details).wrapped_arguments.ToHandleChecked(),
            );
        }
        let mut sanity_check_result = ScriptCompiler_CachedData::kSuccess;
        rt::local!(scd, SerializedCodeData);
        SerializedCodeData::FromCachedData(
            scd,
            isolate,
            cached_data,
            {
                rt::local!(v_1, SerializedCodeData_SourceHash);
                SerializedCodeData_SourceHash::ctor_DirectHandle_String_(
                    v_1,
                    source,
                    wrapped_arguments,
                    (*script_details).origin_options,
                    isolate,
                );
                *v_1
            },
            &raw mut sanity_check_result,
        );
        let _scd = rt::guard(scd);
        if sanity_check_result != ScriptCompiler_CachedData::kSuccess {
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(ToString(sanity_check_result)));
            }
            Histogram::AddSample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        if SerializedCodeData::IsEmpty(scd) {
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        // Deserialize.
        let maybe_result = ObjectDeserializer::DeserializeSharedFunctionInfo(isolate, scd, source);
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if !maybe_result.internal_ToHandle_T_const_282_87837(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        // Check whether the newly deserialized data should be merged into an
        // existing Script from the Isolate compilation cache. If so, perform
        // the merge in a single-threaded manner since this deserialization was
        // single-threaded.
        let mut cached_script = DirectHandle::<Script>::new();
        if maybe_cached_script.internal_ToHandle_T_const_282_87837(&raw mut cached_script) {
            rt::local!(merge, BackgroundMergeTask);
            BackgroundMergeTask::ctor(merge);
            let _merge = rt::guard(merge);
            BackgroundMergeTask::SetUpOnMainThread(merge, isolate, cached_script);
            rt::check!(
                BackgroundMergeTask::HasPendingBackgroundWork(merge),
                V8_Fatal,
                c"merge.HasPendingBackgroundWork()"
            );
            let new_script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            BackgroundMergeTask::BeginMergeInBackground(merge, Isolate::AsLocalIsolate(isolate), new_script);
            rt::check!(
                BackgroundMergeTask::HasPendingForegroundWork(merge),
                V8_Fatal,
                c"merge.HasPendingForegroundWork()"
            );
            result = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                BackgroundMergeTask::CompleteMergeInForeground(merge, isolate, new_script),
            );
        }
        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
            SharedFunctionInfo::script(result.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        Script::set_deserialized(script.op_arrow(), true);
        BaselineBatchCompileIfSparkplugCompiled(isolate, script);
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            PrintF(c"[Deserializing from %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        FinalizeDeserialization(isolate, result, &raw const timer, script_details);
        MaybeDirectHandle::<SharedFunctionInfo>::new_T_259::<SharedFunctionInfo>(
            HandleScope::internal_CloseAndEscape_T_254_693d5::<SharedFunctionInfo>(&raw mut scope, result),
        )
    }
}

impl OffThreadDeserializeData {
    pub unsafe fn GetOnlyScript(this: *mut Self, heap: *mut LocalHeap) -> DirectHandle<Script> {
        let mut previous_persistent_handles = LocalHeap::DetachPersistentHandles(heap);
        let _previous_persistent_handles = rt::guard(&raw mut previous_persistent_handles);
        LocalHeap::AttachPersistentHandles(
            heap,
            unique_ptr_PersistentHandles::new(&raw mut (*this).persistent_handles),
        );
        // Make a non-persistent handle to return.
        let script = direct_handle_LocalHeap_ptr::<Script>(
            (*vector_Handle_Script::op_index(&raw mut (*this).scripts, 0)).internal_op_deref_const_a21ff(),
            heap,
        );
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(heap)).0,
        );
        if previous_persistent_handles.to_bool() {
            LocalHeap::AttachPersistentHandles(
                heap,
                unique_ptr_PersistentHandles::new(&raw mut previous_persistent_handles),
            );
        }
        script
    }
}

impl CodeSerializer {
    pub unsafe fn StartDeserializeOffThread(
        local_isolate: *mut LocalIsolate,
        cached_data: *mut AlignedCachedData,
        data: *mut OffThreadDeserializeData,
    ) {
        rt::local!(scd, SerializedCodeData);
        SerializedCodeData::FromCachedDataWithoutSource(
            scd,
            local_isolate,
            cached_data,
            &raw mut (*data).sanity_check_result,
        );
        let _scd = rt::guard(scd);
        if (*data).sanity_check_result != ScriptCompiler_CachedData::kSuccess {
            // Exit early but don't report yet, we'll re-check this when finishing on
            // the main thread
            return;
        }
        if SerializedCodeData::IsEmpty(scd) {
            return;
        }
        let local_maybe_result =
            OffThreadObjectDeserializer::DeserializeSharedFunctionInfo(local_isolate, scd, &raw mut (*data).scripts);
        (*data).maybe_result =
            LocalHeap::NewPersistentMaybeHandle_3424(LocalIsolate::heap(local_isolate), local_maybe_result);
        unique_ptr_PersistentHandles::op_assign_unique_ptr_PersistentHandles_ref(
            &raw mut (*data).persistent_handles,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(LocalIsolate::heap(local_isolate))).0,
        );
    }

    pub unsafe fn NotifySourceTextAvailable(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *const AlignedCachedData,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Only check the source hash against the immutable cached_data header and
        // write the main-thread-only data->source_sanity_check_result field here. Do
        // not read/write data->sanity_check_result or mutate cached_data->Reject(),
        // as StartDeserializeOffThread may still be running concurrently on a
        // background thread. Full rejection and histogram reporting happen in
        // FinishOffThreadDeserialize.
        rt::local!(scd, SerializedCodeData);
        SerializedCodeData::ctor(scd, cached_data);
        let _scd = rt::guard(scd);
        let sanity_check_result =
            SerializedCodeData::SanityCheckJustSource_Isolate_ptr(scd, isolate, source, script_details);
        (*data).source_sanity_check_result = __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(sanity_check_result);
        sanity_check_result == ScriptCompiler_CachedData::kSuccess
    }

    pub unsafe fn FinishOffThreadDeserialize(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *mut AlignedCachedData,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
        background_merge_task: *mut BackgroundMergeTask,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() || (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        // Do a source sanity check now that we have the source. It's important for
        // FromPartiallySanityCheckedCachedData call that the sanity_check_result
        // holds the result of the off-thread sanity check.
        let mut sanity_check_result = (*data).sanity_check_result;
        rt::local!(scd, SerializedCodeData);
        SerializedCodeData::FromPartiallySanityCheckedCachedData(
            scd,
            isolate,
            cached_data,
            data,
            source,
            script_details,
            &raw mut sanity_check_result,
        );
        let _scd = rt::guard(scd);
        if sanity_check_result != ScriptCompiler_CachedData::kSuccess {
            // The only case where the deserialization result could exist despite a
            // check failure is on a source mismatch, since we can't test for this
            // off-thread.
            // The only kind of sanity check we can't test for off-thread is a source
            // mismatch.
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(ToString(sanity_check_result)));
            }
            Histogram::AddSample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        let mut result = Handle::<SharedFunctionInfo>::new();
        if !(*data).maybe_result.internal_ToHandle_T_const_64_1503d(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Off-thread deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle::<SharedFunctionInfo>::new();
        }
        // Change the result persistent handle into a regular handle.
        result = internal_handle_T_Isolate_ptr_72_3c72b::<SharedFunctionInfo>(
            result.internal_op_deref_const_a21ff(),
            isolate,
        );
        if !background_merge_task.is_null() && BackgroundMergeTask::HasPendingForegroundWork(background_merge_task) {
            let new_script = DirectHandle::<Script>::internal_new_T_674_f08ef(*vector_Handle_Script::op_index(
                &raw mut (*data).scripts,
                0,
            ));
            result = BackgroundMergeTask::CompleteMergeInForeground(background_merge_task, isolate, new_script);
        } else {
            let result_script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(result.internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            // Fix up the source on the script. This should be the only deserialized
            // script, and the off-thread deserializer should have set its source to the
            // empty string. In debug mode the code cache does contain the original
            // source.
            // Check whether the source is reclaimed (replaced by empty string) or
            // unreclaimable (already a read-only string).
            rt::check!(
                HeapLayout::InReadOnlySpace(
                    Script::source(result_script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base
                ),
                V8_Fatal,
                c"HeapLayout::InReadOnlySpace(result_script->source())"
            );
            Script::SetSource(isolate, result_script, source);
            // Fix up the script list to include the newly deserialized script.
            let mut list = Factory::script_list(Isolate::factory(isolate));
            for script in rt::values(
                vector_Handle_Script::begin(&raw mut (*data).scripts).__i_,
                vector_Handle_Script::end(&raw mut (*data).scripts).__i_,
            ) {
                Script::set_deserialized(script.internal_op_arrow_const_e867b().op_arrow(), true);
                BaselineBatchCompileIfSparkplugCompiled(isolate, script.internal_op_deref_const_a21ff());
                list = WeakArrayList::AddToEnd(
                    isolate,
                    list,
                    MaybeObjectDirectHandle::Weak(DirectHandle::<Object>::internal_new_T_674_84c5b::<Script>(script)),
                );
            }
            Heap::SetRootScriptList(
                Isolate::heap(isolate),
                Tagged_Object::new_TaggedImpl_1_usize(list.internal_op_deref_const_a21ff().base.base),
            );
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            PrintF(c"[Finishing off-thread deserialize from %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        FinalizeDeserialization(
            isolate,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(result),
            &raw const timer,
            script_details,
        );
        MaybeDirectHandle::<SharedFunctionInfo>::new_T_263::<SharedFunctionInfo>(
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<SharedFunctionInfo>(&raw mut scope, result),
        )
    }
}

impl SerializedCodeData {
    /// Used when producing. The trusted section starts with the external
    /// references.
    pub unsafe fn ctor_vector_u8_ptr(
        this: *mut Self,
        untrusted_payload: *const vector_JsType,
        external_references_payload: *const vector_JsType,
        trusted_payload: *const vector_JsType,
        cs: *const CodeSerializer,
    ) {
        let made_1 = SerializedData::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SerializedData, owns_data_) + size_of::<bool>(),
        );
        (*this).base.vptr = &raw const SerializedCodeData_VTABLE.0.0.slots as *const rt::Table;
        // Allocate backing store and create result data.
        SerializedData::AllocateWithPayload(
            this as *mut SerializedData,
            Self::kHeaderSize,
            untrusted_payload,
            external_references_payload,
            trusted_payload,
        );
        let _cmp = CmpLEImpl_u32_i32((*this).base.size_, kMaxInt);
        rt::check!(_cmp, V8_Fatal, c"size_ <= kMaxInt");
        // Set header values.
        SerializedData::SetHeaderValue(this as *mut SerializedData, Self::kVersionHashOffset, Version::Hash());
        Self::SetHeaderSourceHash(this, &CodeSerializer::source_hash(cs));
        SerializedData::SetHeaderValue(this as *mut SerializedData, Self::kFlagHashOffset, FlagList::Hash());
        SerializedData::SetHeaderValue(
            this as *mut SerializedData,
            Self::kReadOnlySnapshotChecksumOffset,
            Snapshot::ExtractReadOnlySnapshotChecksum(Isolate::snapshot_blob(Serializer::isolate(
                cs as *const Serializer,
            ))),
        );
        // Zero out any padding in the header.
        const { assert!(Self::kUnalignedHeaderSize <= Self::kHeaderSize) };
        fill_n_u8_ptr_u32_i32(
            (*this).base.data_.offset(Self::kUnalignedHeaderSize as isize),
            Self::kHeaderSize - Self::kUnalignedHeaderSize,
            &0,
        );
        let checksum: u32 = if (*v8_flags.p()).verify_snapshot_checksum.to_bool() {
            Checksum(Self::ChecksummedContent(this))
        } else {
            0
        };
        SerializedData::SetHeaderValue(this as *mut SerializedData, Self::kChecksumOffset, checksum);
    }

    pub unsafe fn SanityCheck(
        this: *const Self,
        expected_ro_snapshot_checksum: u32,
        expected_source_hash: SerializedCodeData_SourceHash,
    ) -> ScriptCompiler_CachedData_CompatibilityCheckResult {
        let result = Self::SanityCheckWithoutSource(this, expected_ro_snapshot_checksum);
        if result != ScriptCompiler_CachedData::kSuccess {
            return result;
        }
        Self::SanityCheckJustSource(this, expected_source_hash)
    }

    pub unsafe fn SanityCheckJustSource_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
    ) -> ScriptCompiler_CachedData_CompatibilityCheckResult {
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                (*script_details).wrapped_arguments.ToHandleChecked(),
            );
        }
        Self::SanityCheckJustSource(this, {
            rt::local!(v_1, SerializedCodeData_SourceHash);
            SerializedCodeData_SourceHash::ctor_DirectHandle_String_(
                v_1,
                source,
                wrapped_arguments,
                (*script_details).origin_options,
                isolate,
            );
            *v_1
        })
    }

    pub unsafe fn SanityCheckJustSource(
        this: *const Self,
        expected_source_hash: SerializedCodeData_SourceHash,
    ) -> ScriptCompiler_CachedData_CompatibilityCheckResult {
        if (*this).base.size_ < Self::kHeaderSize {
            return ScriptCompiler_CachedData::kInvalidHeader;
        }
        let source_hash = Self::GetHeaderSourceHash(this);
        if SerializedCodeData_SourceHash::op_ne(&raw const source_hash, &raw const expected_source_hash) {
            return ScriptCompiler_CachedData::kSourceMismatch;
        }
        ScriptCompiler_CachedData::kSuccess
    }

    pub unsafe fn SanityCheckWithoutSource(
        this: *const Self,
        expected_ro_snapshot_checksum: u32,
    ) -> ScriptCompiler_CachedData_CompatibilityCheckResult {
        if (*this).base.size_ < Self::kHeaderSize {
            return ScriptCompiler_CachedData::kInvalidHeader;
        }
        let magic_number = SerializedData::GetMagicNumber(this as *const SerializedData);
        if magic_number != SerializedData::kMagicNumber {
            return ScriptCompiler_CachedData::kMagicNumberMismatch;
        }
        let version_hash = SerializedData::GetHeaderValue(this as *const SerializedData, Self::kVersionHashOffset);
        if version_hash != Version::Hash() {
            return ScriptCompiler_CachedData::kVersionMismatch;
        }
        let flags_hash = SerializedData::GetHeaderValue(this as *const SerializedData, Self::kFlagHashOffset);
        if flags_hash != FlagList::Hash() {
            return ScriptCompiler_CachedData::kFlagsMismatch;
        }
        let ro_snapshot_checksum =
            SerializedData::GetHeaderValue(this as *const SerializedData, Self::kReadOnlySnapshotChecksumOffset);
        if ro_snapshot_checksum != expected_ro_snapshot_checksum {
            return ScriptCompiler_CachedData::kReadOnlySnapshotChecksumMismatch;
        }
        let payload_length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset);
        let max_payload_length = (*this).base.size_.wrapping_sub(Self::kHeaderSize);
        if payload_length > max_payload_length {
            return ScriptCompiler_CachedData::kLengthMismatch;
        }
        if SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset)
            > payload_length
        {
            return ScriptCompiler_CachedData::kLengthMismatch;
        }
        if (*v8_flags.p()).verify_snapshot_checksum.to_bool() {
            let checksum = SerializedData::GetHeaderValue(this as *const SerializedData, Self::kChecksumOffset);
            if Checksum(Self::ChecksummedContent(this)) != checksum {
                return ScriptCompiler_CachedData::kChecksumMismatch;
            }
        }
        ScriptCompiler_CachedData::kSuccess
    }

    pub unsafe fn SetHeaderSourceHash(this: *mut Self, hash: *const SerializedCodeData_SourceHash) {
        rt::memcpy_inline(
            (*this).base.data_.offset(Self::kSourceHashOffset as isize) as *mut rt::c_void,
            SerializedCodeData_SourceHash::data(hash) as *const rt::c_void,
            SerializedCodeData_SourceHash::kSize as usize,
        );
    }

    pub unsafe fn GetHeaderSourceHash(this: *const Self) -> SerializedCodeData_SourceHash {
        rt::local!(v_1, SerializedCodeData_SourceHash);
        SerializedCodeData_SourceHash::ctor(v_1, (*this).base.data_.offset(Self::kSourceHashOffset as isize));
        *v_1
    }
}

pub unsafe fn HashString(ctx: *mut sha256_state_st, isolate: *mut Isolate, mut string: DirectHandle<String_>) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
    let mut length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    SHA256_Update(ctx, &raw mut length as *const rt::c_void, size_of::<u32>());
    let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
    let _access_guard = rt::guard(&raw mut access_guard);
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
        &raw mut flat,
        string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        &raw const no_gc,
        &raw const access_guard,
    );
    if String__FlatContent::IsOneByte(&raw const flat) {
        let chars = String__FlatContent::ToOneByteVector(&raw const flat);
        SHA256_Update(ctx, chars.begin() as *const rt::c_void, chars.length() as usize);
    } else {
        let chars = String__FlatContent::ToUC16Vector(&raw const flat);
        SHA256_Update(
            ctx,
            chars.begin() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u16>()),
        );
    }
}

impl SerializedCodeData_SourceHash {
    pub unsafe fn ctor_DirectHandle_String_(
        this: *mut Self,
        source: DirectHandle<String_>,
        wrapped_arguments: DirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        isolate: *mut Isolate,
    ) {
        if (*v8_flags.p()).code_cache_source_hash_sha256.to_bool() {
            rt::local!(ctx, sha256_state_st);
            SHA256_Init(ctx);
            // Hash compilation-affecting metadata bits into the SHA-256 context.
            // Only IsModule() in ScriptOriginOptions affects how JS source text is
            // parsed and compiled into bytecode.
            let mut flags: u8 = 0;
            if !wrapped_arguments.is_null() {
                flags |= 1;
            }
            if origin_options.IsModule() {
                flags |= 2;
            }
            SHA256_Update(ctx, &raw mut flags as *const rt::c_void, size_of::<u8>());
            // For CompileFunction, wrapped_arguments holds the parameter names (while
            // source only holds the function body). Hash the argument count and each
            // length-prefixed parameter string so parameter changes invalidate the
            // cache.
            if !wrapped_arguments.is_null() {
                let mut argc = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                    wrapped_arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
                ));
                SHA256_Update(ctx, &raw mut argc as *const rt::c_void, size_of::<u32>());
                let mut i: u32 = 0;
                while i < argc {
                    let arg = DirectHandle::<String_>::internal_new_T_Isolate_ptr_439a9(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                                wrapped_arguments.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase<FixedArray, Object>,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    HashString(ctx, isolate, arg);
                    i += 1;
                }
            }
            HashString(ctx, isolate, source);
            SHA256_Final(__Cr_array_b7f31::<u8, 32>::data(&raw mut (*this).data_), ctx);
        } else {
            __Cr_array_b7f31::<u8, 32>::fill(&raw mut (*this).data_, &0);
            const {
                assert!(
                    String_::kMaxLength <= BitField_u32_0_29::base_kMax_14cac,
                    "String length must fit into a LengthField"
                )
            };
            let mut hash: u32 = 0;
            hash = BitField_u32_0_29::update_u32_u32::<
                { BitField_u32_0_29::base_kMask_1006c },
                { BitField_u32_0_29::base_kMax_14cac },
                { base_kShift_185f4 },
            >(hash, String_::length(source.op_arrow().internal_op_arrow_const_e867b().op_arrow()));
            hash = BitField_bool_29_1::update_u32_bool::<{ BitField_bool_29_1::base_kMask_1d1c1 }, { base_kShift_445f6 }>(
                hash,
                !wrapped_arguments.is_null(),
            );
            hash = BitField_bool_30_1::update_u32_bool::<{ BitField_bool_30_1::base_kMask_4f662 }, { base_kShift_ef6c2 }>(
                hash,
                origin_options.IsModule(),
            );
            WriteLittleEndianValue_usize::<u32>(
                __Cr_array_b7f31::<u8, 32>::data(&raw mut (*this).data_) as usize,
                hash,
            );
        }
    }
}

impl SerializedCodeData {
    /// Return ScriptData object and relinquish ownership over it to the caller.
    pub unsafe fn GetScriptData(this: *mut Self) -> *mut AlignedCachedData {
        let result = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
        AlignedCachedData::ctor(result, (*this).base.data_, (*this).base.size_ as i32);
        AlignedCachedData::AcquireDataOwnership(result);
        (*this).base.owns_data_ = false;
        (*this).base.data_ = std::ptr::null_mut::<u8>();
        result
    }

    pub unsafe fn UntrustedPayload(this: *const Self) -> base_Vector_d161b<u8> {
        let trusted_length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        let payload =
            (*this).base.data_.offset(Self::kHeaderSize as isize).offset(trusted_length as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset)
                .wrapping_sub(trusted_length);
        base_Vector_d161b::<u8>::new_T_usize(payload, length as usize)
    }

    pub unsafe fn TrustedPayload(this: *const Self) -> base_Vector_d161b<u8> {
        let payload = (*this).base.data_.offset(Self::kHeaderSize as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        base_Vector_d161b::<u8>::new_T_usize(payload, length as usize)
    }
}

impl CodeSerializer {
    /// For %GetCodeCache and %ConsumeCodeCache. Returns the untrusted section of
    /// `cache`.
    pub unsafe fn UntrustedPayloadForTesting(cache: base_Vector_d161b<u8>) -> base_Vector_d161b<u8> {
        SerializedCodeData::UntrustedPayload(
            &rt::scoped(SerializedCodeData::new_u8_ptr(
                cache.begin(),
                checked_cast_i32_CheckOnFailure_usize(cache.size()),
            ))
            .0,
        )
    }

    /// Returns `header_and_trusted_section`, followed by `untrusted` and padding,
    /// with the payload length updated.
    pub unsafe fn WithUntrustedPayloadForTesting(
        ret: *mut vector_JsType,
        header_and_trusted_section: base_Vector_d161b<u8>,
        untrusted: base_Vector_d161b<u8>,
    ) {
        vector_JsType::__Cr_ctor_T_T_211_f6147(
            ret,
            header_and_trusted_section.begin(),
            header_and_trusted_section.end(),
        );
        let _result = rt::guard(ret);
        vector_JsType::insert_const_u8_ptr_0(
            ret,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
            untrusted.begin(),
            untrusted.end(),
        );
        // Pad like Serializer::Pad: GetUint30 always reads 4 bytes, so a stream
        // needs 3 bytes after its last operand even if it is already aligned.
        vector_JsType::insert___wrap_iter_const_u8_ptr_usize_u8_ref(
            ret,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(ret)),
            size_of::<i32>() - 1,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_JsType::size(ret), kPointerAlignment) {
            vector_JsType::__Cr_push_back_T_65ae3(ret, SerializerDeserializer::kNop);
        }
        let mut scd = SerializedCodeData::new_u8_ptr(
            vector_JsType::data(ret),
            checked_cast_i32_CheckOnFailure_usize(vector_JsType::size(ret)),
        );
        let _scd = rt::guard(&raw mut scd);
        SerializedData::SetHeaderValue(
            &raw mut scd.base,
            SerializedData::kPayloadLengthOffset,
            checked_cast_u32_CheckOnFailure_usize(
                vector_JsType::size(ret).wrapping_sub(SerializedCodeData::kHeaderSize as usize),
            ),
        );
        core::mem::forget(_result);
    }
}

impl SerializedCodeData {
    pub unsafe fn ctor(this: *mut Self, data: *const AlignedCachedData) {
        let made_1 =
            SerializedData::new_u8_ptr(AlignedCachedData::data(data) as *mut u8, AlignedCachedData::length(data));
        rt::copy_bytes(
            this as *mut u8,
            &raw const made_1 as *const u8,
            offset_of!(SerializedData, owns_data_) + size_of::<bool>(),
        );
        (*this).base.vptr = &raw const SerializedCodeData_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Used when consuming.
    pub unsafe fn FromCachedData(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        expected_source_hash: SerializedCodeData_SourceHash,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        rt::local!(scd, Self);
        Self::ctor(scd, cached_data);
        let _scd = rt::guard(scd);
        *rejection_result = Self::SanityCheck(
            scd,
            Snapshot::ExtractReadOnlySnapshotChecksum(Isolate::snapshot_blob(isolate)),
            expected_source_hash,
        );
        if *rejection_result != ScriptCompiler_CachedData::kSuccess {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(scd);
    }

    /// For cached data which is consumed before the source is available (e.g.
    /// off-thread).
    pub unsafe fn FromCachedDataWithoutSource(
        ret: *mut Self,
        local_isolate: *mut LocalIsolate,
        cached_data: *mut AlignedCachedData,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        rt::local!(scd, Self);
        Self::ctor(scd, cached_data);
        let _scd = rt::guard(scd);
        *rejection_result = Self::SanityCheckWithoutSource(
            scd,
            Snapshot::ExtractReadOnlySnapshotChecksum(LocalIsolate::snapshot_blob(local_isolate)),
        );
        if *rejection_result != ScriptCompiler_CachedData::kSuccess {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(scd);
    }

    /// For cached data which was previously already sanity checked by
    /// FromCachedDataWithoutSource. The rejection result from that call should be
    /// passed into this one.
    pub unsafe fn FromPartiallySanityCheckedCachedData(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        data: *const OffThreadDeserializeData,
        source: DirectHandle<String_>,
        script_details: *const ScriptDetails,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        // The previous call to FromCachedDataWithoutSource may have already rejected
        // the cached data, so reuse the previous rejection result if it's not a
        // success.
        *rejection_result = (*data).sanity_check_result;
        if *rejection_result != ScriptCompiler_CachedData::kSuccess {
            // FromCachedDataWithoutSource doesn't check the source, so there can't be
            // a source mismatch.
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        rt::local!(scd, Self);
        Self::ctor(scd, cached_data);
        let _scd = rt::guard(scd);
        if (*data).source_sanity_check_result.base.base.base.base.base.__Cr_has_value_const_bef97() {
            *rejection_result =
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_const_d5249(&raw const (*data).source_sanity_check_result);
        } else {
            *rejection_result = Self::SanityCheckJustSource_Isolate_ptr(scd, isolate, source, script_details);
        }
        if *rejection_result != ScriptCompiler_CachedData::kSuccess {
            // This check only checks the source, so the only possible failure is a
            // source mismatch.
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(scd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedCachedData {
    pub bits: u8,
    pub data_: *const u8,
    pub length_: i32,
}

impl AlignedCachedData {
    #[inline(always)]
    pub unsafe fn owns_data_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_owns_data_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn rejected_(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_rejected_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

impl rt::Destroy for AlignedCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlignedCachedData) { AlignedCachedData::dtor(this) }
}

impl AlignedCachedData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).owns_data_() {
            internal_DeleteArray_T_63_a7703::<u8>((*this).data_);
        }
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn rejected(this: *const Self) -> bool { (*this).rejected_() }

    #[inline]
    pub unsafe fn Reject(this: *mut Self) { (*this).set_rejected_(true); }

    #[inline]
    pub unsafe fn HasDataOwnership(this: *const Self) -> bool { (*this).owns_data_() }

    #[inline]
    pub unsafe fn AcquireDataOwnership(this: *mut Self) { (*this).set_owns_data_(true); }

    #[inline]
    pub unsafe fn ReleaseDataOwnership(this: *mut Self) { (*this).set_owns_data_(false); }
}

/// For code cache fuzzing. A copy of a code cache that ends right before an
/// inaccessible page, which the sandbox crash filter treats as safe to read.
/// Reads outside the sandbox are not part of the attacker model, but the filter
/// would still report them, and a truncated or malformed untrusted section
/// easily causes small reads past its end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardedCodeCacheForTesting {
    pub memory_: VirtualMemory,
    pub guard_page_: usize,
    pub data_: base_Vector_d161b<u8>,
}

impl rt::Destroy for GuardedCodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut GuardedCodeCacheForTesting) { GuardedCodeCacheForTesting::dtor(this) }
}

impl GuardedCodeCacheForTesting {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data_.begin() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).data_.length() }
}

// If this fails, update the static_assert AND the code_cache_reject_reason
// histogram definition.
const _: () = assert!(ScriptCompiler_CachedData::kLast as i32 == 9);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeData {
    pub maybe_result: MaybeHandle<SharedFunctionInfo>,
    pub scripts: vector_Handle_Script,
    pub persistent_handles: unique_ptr_PersistentHandles,
    pub sanity_check_result: ScriptCompiler_CachedData_CompatibilityCheckResult,
    pub source_sanity_check_result: __Cr_optional_15d95<u32>,
}

impl OffThreadDeserializeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            maybe_result: MaybeHandle::<SharedFunctionInfo>::new(),
            scripts: vector_Handle_Script::new(),
            persistent_handles: unique_ptr_PersistentHandles::new_157(),
            sanity_check_result: ScriptCompiler_CachedData::kSuccess,
            source_sanity_check_result: __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).persistent_handles);
        vector_Handle_Script::__Cr_dtor_6810b(&raw mut (*this).scripts);
    }

    #[inline]
    pub unsafe fn HasResult(this: *const Self) -> bool { !(*this).maybe_result.base.is_null() }
}

/// Wrapper around ScriptData to provide code-serializer-specific functionality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeData {
    pub base: SerializedData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeData_vtable {
    pub destroy: unsafe fn(*mut SerializedCodeData),
    pub delete: unsafe fn(*mut SerializedCodeData),
}

impl rt::Destroy for SerializedCodeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SerializedCodeData) { SerializedCodeData::dtor(this) }
}

pub static SerializedCodeData_VTABLE: rt::Const<(rt::VTable<SerializedCodeData_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SerializedCodeData_vtable {
            destroy: SerializedCodeData::dtor,
            delete: |p0| unsafe {
                SerializedCodeData::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl SerializedCodeData {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        let mut this = Self { base: SerializedData::new_SerializedData_ref(p1 as *mut SerializedData) };
        this.base.vptr = &raw const SerializedCodeData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SerializedData::dtor(this as *mut SerializedData); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeData_SourceHash {
    pub data_: __Cr_array_b7f31<u8, 32>,
}

impl SerializedCodeData_SourceHash {
    pub const kSize: u32 = kSizeOfSha256Digest as u32;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 {
        __Cr_array_b7f31::<u8, 32>::data_const(&raw const (*this).data_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq::<u8, 32>(&raw const (*this).data_, &raw const (*other).data_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, bytes: *const u8) {
        rt::memmove_inline(__Cr_array_b7f31::<u8, 32>::data(&raw mut (*this).data_), bytes, 32usize);
    }
}

impl SerializedCodeData {
    /// The data header consists of uint32_t-sized entries (except for the 256-bit
    /// source hash):
    pub const kVersionHashOffset: u32 = SerializedData::kTrustedPayloadLengthOffset + kUInt32Size as u32;

    pub const kSourceHashOffset: u32 = Self::kVersionHashOffset + kUInt32Size as u32;

    pub const kFlagHashOffset: u32 = Self::kSourceHashOffset.wrapping_add(kSizeOfSha256Digest as u32);

    pub const kReadOnlySnapshotChecksumOffset: u32 = Self::kFlagHashOffset + kUInt32Size as u32;

    pub const kChecksumOffset: u32 = Self::kReadOnlySnapshotChecksumOffset + kUInt32Size as u32;

    pub const kUnalignedHeaderSize: u32 = Self::kChecksumOffset + kUInt32Size as u32;

    pub const kHeaderSize: u32 =
        ((Self::kUnalignedHeaderSize as isize + kPointerAlignmentMask) & !kPointerAlignmentMask) as u32;

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset) == 0
    }

    #[inline]
    pub unsafe fn new_u8_ptr(data: *const u8, size: i32) -> Self {
        let mut this = Self { base: SerializedData::new_u8_ptr(data as *mut u8, size) };
        this.base.vptr = &raw const SerializedCodeData_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn ChecksummedContent(this: *const Self) -> base_Vector_d161b<u8> {
        base_Vector_d161b::<u8>::new_T_usize(
            (*this).base.data_.offset(Self::kHeaderSize as isize),
            (*this).base.size_.wrapping_sub(Self::kHeaderSize) as usize,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSerializer {
    pub base: Serializer,
    pub source_hash_: SerializedCodeData_SourceHash,
    pub trusted_serializer_: TrustedSectionSerializer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSerializer_vtable {
    pub destroy: unsafe fn(*mut CodeSerializer),
    pub delete: unsafe fn(*mut CodeSerializer),
    pub VisitRootPointers: unsafe fn(*mut CodeSerializer, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut CodeSerializer, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut CodeSerializer, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut CodeSerializer, usize, usize),
    pub Synchronize: unsafe fn(*mut CodeSerializer, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const CodeSerializer) -> GarbageCollector,
    pub SerializeDeferredObject: unsafe fn(*mut CodeSerializer, usize),
    pub SerializeObjectImpl: unsafe fn(*mut CodeSerializer, usize, SerializerDeserializer_SlotType),
    pub MustBeDeferred: unsafe fn(*mut CodeSerializer, usize) -> bool,
    pub SerializeSlicedStringsAsSequentialStrings: unsafe fn(*const CodeSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut CodeSerializer) -> *mut TrustedSectionSerializer,
    pub SerializeTrustedExternalReference: unsafe fn(*mut CodeSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for CodeSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeSerializer) { CodeSerializer::dtor(this) }
}

pub static CodeSerializer_VTABLE: rt::Const<(rt::VTable<CodeSerializer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeSerializer_vtable {
        destroy: CodeSerializer::dtor,
        delete: |p0| unsafe {
            CodeSerializer::dtor(p0);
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
        SerializeDeferredObject: |p0, p1| unsafe { CodeSerializer::SerializeDeferredObject(p0, rt::same_bytes(p1)) },
        SerializeObjectImpl: |p0, p1, p2| unsafe { CodeSerializer::SerializeObjectImpl(p0, rt::same_bytes(p1), p2) },
        MustBeDeferred: |p0, p1| unsafe { Serializer::MustBeDeferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
        SerializeSlicedStringsAsSequentialStrings: CodeSerializer::SerializeSlicedStringsAsSequentialStrings,
        trusted_serializer: CodeSerializer::trusted_serializer,
        SerializeTrustedExternalReference: |p0, p1, p2| unsafe {
            CodeSerializer::SerializeTrustedExternalReference(p0, rt::same_bytes(p1), p2)
        },
    },
},));

/// The external pointer tags that a code cache may contain.
pub static CodeSerializer_kSerializableExternalPointerTags: rt::Const<array_ExternalPointerTag_0> =
    rt::Const::new(rt::zeroed());

impl CodeSerializer {
    #[inline]
    pub unsafe fn source_hash(this: *const Self) -> SerializedCodeData_SourceHash { (*this).source_hash_ }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const CodeSerializer_VTABLE.0.0.slots as *const rt::Table;
        Serializer::OutputStatistics(this as *mut Serializer, c"CodeSerializer".as_ptr());
        TrustedSectionSerializer::dtor(&raw mut (*this).trusted_serializer_);
        Serializer::dtor(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        &raw mut (*this).trusted_serializer_
    }

    /// Slices usually refer to the script source (e.g. debug magic comment
    /// values), which is an attached object: off-thread deserialization attaches
    /// a placeholder instead of the source.
    #[inline]
    pub unsafe fn SerializeSlicedStringsAsSequentialStrings(this: *const Self) -> bool { true }
}
