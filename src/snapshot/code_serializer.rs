// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h

use crate::imports::{SHA256_Final, SHA256_Init, SHA256_Update, stdout};
use crate::include::v8_internal::{ExternalPointerTag, MB, kNullAddress};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{
    PageAllocator, PageAllocator_AllocationHint, PageAllocator_vtable, TracingController_vtable,
};
use crate::include::v8_script::{ScriptCompiler_CachedData, ScriptCompiler_CachedData_CompatibilityCheckResult};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::openssl::sha2::sha256_state_st;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::bit_field::{BitField_bool_29_1, BitField_bool_30_1, BitField_u32_0_29};
use crate::src::base::container_utils::contains_dc55;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::memory::WriteLittleEndianValue_u32;
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_usize, checked_cast_usize_CheckOnFailure_i32,
};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::{Stack, Stack_PreventNonDefaultParameters, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{VectorOf_u8, Vector_const_u8};
use crate::src::baseline::baseline::CanCompileWithBaseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compiler::SetScriptFieldsFromDetails;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder_Value;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    CachedTieringDecision, GarbageCollector, allocation_type, cached_tiering_decision, kAcquireLoad, kMaxInt,
    kPointerAlignment, kPointerAlignmentMask, kUInt32Size, thread_kind,
};
use crate::src::copies::base::logging::CmpLEImpl_u32_i32;
use crate::src::copies::base::macros::{IsAligned_i32_isize, IsAligned_isize_isize, IsAligned_usize_isize};
use crate::src::copies::lib::__algorithm::copy_n::{copy_n_const_u8_ptr_i32_u8_ptr_0, copy_n_const_u8_ptr_usize_u8_ptr_0};
use crate::src::copies::lib::__algorithm::fill_n::fill_n_u8_ptr_u32_i32;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_u8_ptr;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::src::copies::lib::__optional::optional::{
    optional_CompatibilityCheckResult, optional_DisallowSandboxAccess, optional_Tagged_DebugInfo,
};
use crate::src::copies::lib::__vector::vector::{vector_Handle_Script, vector_u8};
use crate::src::copies::lib::array::{array_ExternalPointerTag_0, array_u8_32, op_eq_u8_32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_BytecodeArray, DirectHandle_DebugInfo, DirectHandle_DependentCode, DirectHandle_FixedArray,
    DirectHandle_Name, DirectHandle_Object, DirectHandle_Script, DirectHandle_SharedFunctionInfo, DirectHandle_String_,
    HandleScope, Handle_HeapObject, Handle_SharedFunctionInfo, direct_handle_AbstractCode, direct_handle_DebugInfo,
    direct_handle_DependentCode, direct_handle_FixedArray, direct_handle_Script_Tagged_Script_LocalHeap_ptr_151,
    handle_BytecodeArray, handle_SharedFunctionInfo,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_Script, MaybeDirectHandle_SharedFunctionInfo, MaybeHandle_SharedFunctionInfo,
    MaybeObjectDirectHandle,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::{
    Cast_AbstractCode_Code_DirectHandle, Cast_ScopeInfo_HeapObject_Handle, Cast_Script_HeapObject_Tagged,
    Cast_String__Object_Tagged, Cast_String__c240, Cast_d483, OutsideSandboxCast_InterpreterData_a42c,
};
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{TaggedArrayBase_FixedArray_Object, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, IsInterpreterData_Tagged_HeapObject, IsString};
use crate::src::objects::instance_type::{
    InstanceType, IsContext_InstanceType, IsInstructionStream_InstanceType, IsJSFunction_InstanceType,
    IsJSGlobalObject_InstanceType, IsJSGlobalProxy_InstanceType, IsMap_InstanceType, IsScopeInfo_InstanceType,
    IsScript_InstanceType, IsSharedFunctionInfo_InstanceType,
};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{ShortPrint__IO_FILE_ptr, UPDATE_WRITE_BARRIER};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{Script, Script_PositionInfo, script_offset_flag};
use crate::src::objects::shared_function_info::{
    InterpreterData, IsCompiledScope, SharedFunctionInfo, SharedFunctionInfo_ScriptIterator,
};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::string::{SharedStringAccessGuardIfNeeded, String_, String__FlatContent};
use crate::src::objects::tagged::{
    Tagged_5761, Tagged_FixedArray, Tagged_HeapObject, Tagged_Object, Tagged_Script, Tagged_String_,
};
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
use crate::src::utils::allocation::{DeleteArray_const_u8, GetPlatformPageAllocator, NewArray_u8, VirtualMemory};
use crate::src::utils::memcopy::CopyBytes_u8;
use crate::src::utils::sha_256::kSizeOfSha256Digest;
use crate::src::utils::utils::PrintF;
use crate::src::utils::version::Version;

impl AlignedCachedData {
    pub unsafe fn ctor(this: *mut Self, data: *const u8, length: i32) {
        (*this).bits = 0;
        (*this).data_ = data;
        (*this).length_ = length;
        if !IsAligned_isize_isize(data as usize as isize, kPointerAlignment) {
            let copy = NewArray_u8(length as usize);
            CopyBytes_u8(copy, data, length as usize);
            (*this).data_ = copy;
            Self::AcquireDataOwnership(this);
        }
    }
}

impl GuardedCodeCacheForTesting {
    pub unsafe fn ctor(this: *mut Self, data: *const u8, length: i32) {
        VirtualMemory::ctor(&raw mut (*this).memory_);
        (*this).guard_page_ = kNullAddress;
        (*this).data_ = Vector_const_u8::new();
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
            VirtualMemory::op_assign(&raw mut (*this).memory_, t_1.live())
        };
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
        rt::check!(IsAligned_i32_isize(length, kPointerAlignment), V8_Fatal, c"IsAligned(length, kPointerAlignment)");
        let copy = (*this).guard_page_.wrapping_sub(length as usize) as *mut u8;
        copy_n_const_u8_ptr_i32_u8_ptr_0(data, length, copy);
        (*this).data_ = VectorOf_u8(copy, length as usize).to_Vector_const_u8_u8();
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

    // static
    pub unsafe fn Serialize(isolate: *mut Isolate, info: Handle_SharedFunctionInfo) -> *mut ScriptCompiler_CachedData {
        let mut histogram_timer = rt::room!(NestedTimedHistogramScope);
        NestedTimedHistogramScope::ctor(
            &raw mut histogram_timer,
            Counters::compile_serialize(Isolate::counters(isolate)),
            std::ptr::null_mut::<Isolate>(),
        );
        let _histogram_timer = rt::guard(&raw mut histogram_timer);
        let mut trace_event_unique_category_group_enabled101: *const u8 =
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
        let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
            Cast_Script_HeapObject_Tagged(
                SharedFunctionInfo::script(info.op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if (*v8_flags.p()).trace_serializer.to_bool() {
            PrintF(c"[Serializing from".as_ptr(), rt::va!());
            ShortPrint__IO_FILE_ptr(Script::name(script.op_arrow().op_arrow().op_arrow()), *stdout.p());
            PrintF(c"]\n".as_ptr(), rt::va!());
        }
        // Serialize code object.
        let source = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
            Cast_String__c240(
                Script::source(script.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let mut wrapped_arguments = DirectHandle_FixedArray::new();
        if Script::is_wrapped(script.op_arrow().op_arrow().op_arrow()) {
            wrapped_arguments = DirectHandle_FixedArray::new_Tagged_FixedArray_Isolate_ptr(
                Script::wrapped_arguments(script.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::large!(cs, Self);
        Self::ctor(cs, isolate, {
            rt::large!(v_2, SerializedCodeData_SourceHash);
            SerializedCodeData_SourceHash::ctor_DirectHandle_String_(
                v_2,
                source,
                wrapped_arguments,
                Script::origin_options(script.op_arrow().op_arrow().op_arrow()),
                isolate,
            );
            *v_2
        });
        let _cs = rt::guard(cs);
        SerializerReferenceMap::AddAttachedReference(
            Serializer::reference_map(cs as *mut Serializer),
            source.op_deref().base,
        );
        let cached_data = Self::SerializeSharedFunctionInfo(cs, info);
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            PrintF(c"[Serializing to %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        let result: *mut ScriptCompiler_CachedData =
            rt::operator_new(size_of::<ScriptCompiler_CachedData>()) as *mut ScriptCompiler_CachedData;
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
        info: Handle_SharedFunctionInfo,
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
        let mut data = rt::room!(SerializedCodeData);
        SerializedCodeData::ctor_vector_u8_ptr(
            &raw mut data,
            Serializer::Payload(this as *const Serializer),
            TrustedSectionSerializer::ExternalReferencesPayload(&raw const (*this).trusted_serializer_),
            Serializer::Payload(&raw const (*this).trusted_serializer_.base),
            this,
        );
        let _data = rt::guard(&raw mut data);
        SerializedCodeData::GetScriptData(&raw mut data)
    }

    pub unsafe fn SerializeTrustedExternalReference(
        this: *mut Self,
        reference: ExternalReferenceEncoder_Value,
        tag: ExternalPointerTag,
    ) -> bool {
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            contains_dc55(*CodeSerializer_kSerializableExternalPointerTags.p(), &raw const tag),
            V8_Fatal,
            c"base::contains(kSerializableExternalPointerTags, tag)"
        );
        Serializer::SerializeTrustedExternalReference(this as *mut Serializer, reference, tag)
    }

    pub unsafe fn SerializeObjectImpl(
        this: *mut Self,
        mut obj: Handle_HeapObject,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        // NOTE(mmarchini): If we try to serialize an InterpreterData our process
        // will crash since it stores a code object. Instead, we serialize the
        // bytecode array stored within the InterpreterData, which is the important
        // information. On deserialization we'll create our code objects again, if
        // --interpreted-frames-native-stack is on. See v8:9122 for more context
        if Isolate::interpreted_frames_native_stack(Serializer::isolate(this as *const Serializer))
            && IsInterpreterData_Tagged_HeapObject(obj.op_deref())
        {
            obj = Handle_HeapObject::new_BytecodeArray(handle_BytecodeArray(
                InterpreterData::bytecode_array(
                    OutsideSandboxCast_InterpreterData_a42c(obj, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow(),
                ),
                Serializer::isolate(this as *const Serializer),
            ));
        }
        let raw: Tagged_HeapObject = obj.op_deref();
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
        let instance_type: InstanceType = Map::instance_type(HeapObject::map(raw.op_arrow()).op_arrow());
        rt::check!(
            !IsInstructionStream_InstanceType(instance_type),
            V8_Fatal,
            c"!InstanceTypeChecker::IsInstructionStream(instance_type)"
        );
        rt::check!(!IsMap_InstanceType(instance_type), V8_Fatal, c"!InstanceTypeChecker::IsMap(instance_type)");
        rt::check!(!IsJSGlobalProxy_InstanceType(instance_type) && !IsJSGlobalObject_InstanceType(instance_type), V8_Fatal, c"!InstanceTypeChecker::IsJSGlobalProxy(instance_type) && !InstanceTypeChecker::IsJSGlobalObject(instance_type)");
        rt::check!(
            !HeapObject::NeedsRehashing(obj.op_arrow().op_arrow())
                || HeapObject::CanBeRehashed(obj.op_arrow().op_arrow()),
            V8_Fatal,
            c"obj->NeedsRehashing() implies obj->CanBeRehashed()"
        );
        rt::check!(
            !IsJSFunction_InstanceType(instance_type) && !IsContext_InstanceType(instance_type),
            V8_Fatal,
            c"!InstanceTypeChecker::IsJSFunction(instance_type) && !InstanceTypeChecker::IsContext(instance_type)"
        );
        Self::SerializeGeneric(this, obj, slot_type);
    }

    pub unsafe fn SerializeDeferredObject(this: *mut Self, obj: Handle_HeapObject) {
        Self::SerializeGeneric(this, obj, serializer_deserializer_slot_type::kAnySlot);
    }

    pub unsafe fn SerializeGeneric(
        this: *mut Self,
        heap_object: Handle_HeapObject,
        slot_type: SerializerDeserializer_SlotType,
    ) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(Serializer::isolate(this as *const Serializer));
        let instance_type = Map::instance_type(HeapObject::map(heap_object.op_arrow().op_arrow()).op_arrow());
        if IsScript_InstanceType(instance_type) {
            let mut host_options = DirectHandle_FixedArray::new();
            let script_obj = Cast_Script_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug());
            // We don't want to serialize host options to avoid serializing
            // unnecessary object graph.
            host_options = direct_handle_FixedArray(
                Script::host_defined_options(script_obj.op_arrow()),
                Serializer::isolate(this as *const Serializer),
            );
            Script::set_host_defined_options(
                script_obj.op_arrow(),
                Tagged_FixedArray::new_ReadOnly_FixedArray(roots.empty_fixed_array()),
                UPDATE_WRITE_BARRIER,
            );
            {
                let mut serializer =
                    Serializer_ObjectSerializer::new(this as *mut Serializer, heap_object, &raw mut (*this).base.sink_);
                let _serializer = rt::guard(&raw mut serializer);
                Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
            }
            let script_obj = Cast_Script_HeapObject_Tagged(heap_object.op_deref(), SourceLocation::CurrentIfDebug());
            Script::set_host_defined_options(script_obj.op_arrow(), host_options.op_deref(), UPDATE_WRITE_BARRIER);
            return;
        } else if IsSharedFunctionInfo_InstanceType(instance_type) {
            let mut debug_info = DirectHandle_DebugInfo::new();
            let mut cached_tiering_decision: CachedTieringDecision = 0;
            let mut restore_bytecode: bool = false;
            let sfi = Cast_d483(heap_object.op_deref(), SourceLocation::CurrentIfDebug());
            let mut maybe_debug_info =
                SharedFunctionInfo::TryGetDebugInfo(sfi.op_arrow(), Serializer::isolate(this as *const Serializer));
            if maybe_debug_info.to_bool() {
                debug_info = direct_handle_DebugInfo(
                    *optional_Tagged_DebugInfo::__Cr_value_da7f7(&raw mut maybe_debug_info),
                    Serializer::isolate(this as *const Serializer),
                );
                // Clear debug info.
                if DebugInfo::HasInstrumentedBytecodeArray(debug_info.op_arrow().op_arrow().op_arrow()) {
                    restore_bytecode = true;
                    SharedFunctionInfo::SetActiveBytecodeArray(
                        sfi.op_arrow(),
                        DebugInfo::OriginalBytecodeArray(
                            debug_info.op_arrow().op_arrow().op_arrow(),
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
            let sfi = Cast_d483(heap_object.op_deref(), SourceLocation::CurrentIfDebug());
            if restore_bytecode {
                SharedFunctionInfo::SetActiveBytecodeArray(
                    sfi.op_arrow(),
                    DebugInfo::debug_bytecode_array(debug_info.op_arrow().op_arrow().op_arrow()),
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
            let scope_info = Cast_ScopeInfo_HeapObject_Handle(heap_object, SourceLocation::CurrentIfDebug());
            let mut dependent_code = DirectHandle_DependentCode::new();
            let mut restore_dependent_code: bool = false;
            if ScopeInfo::SloppyEvalCanExtendVars(scope_info.op_arrow().op_arrow()) {
                // If |scope_info| has a dependent code field, serialize it as an empty
                // dependent code in order to avoid accidental serialization of optimized
                // code.
                let empty_dependent_code = DependentCode::empty_dependent_code(&ReadOnlyRoots::new_Isolate_ptr(
                    Serializer::isolate(this as *const Serializer),
                ));
                if ScopeInfo::dependent_code(scope_info.op_arrow().op_arrow())
                    .base
                    .base
                    .op_ne_1_usize(empty_dependent_code.base.base)
                {
                    dependent_code = direct_handle_DependentCode(
                        ScopeInfo::dependent_code(scope_info.op_arrow().op_arrow()),
                        Serializer::isolate(this as *const Serializer),
                    );
                    restore_dependent_code = true;
                    ScopeInfo::set_dependent_code(
                        scope_info.op_arrow().op_arrow(),
                        empty_dependent_code,
                        UPDATE_WRITE_BARRIER,
                    );
                }
            }
            {
                let mut serializer = Serializer_ObjectSerializer::new(
                    this as *mut Serializer,
                    Handle_HeapObject::new_ScopeInfo(scope_info),
                    &raw mut (*this).base.sink_,
                );
                let _serializer_3 = rt::guard(&raw mut serializer);
                Serializer_ObjectSerializer::Serialize(&raw mut serializer, slot_type);
            }
            if restore_dependent_code {
                ScopeInfo::set_dependent_code(
                    scope_info.op_arrow().op_arrow(),
                    dependent_code.op_deref(),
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

// NOTE(mmarchini): when v8_flags.interpreted_frames_native_stack is on, we want
// to create duplicates of InterpreterEntryTrampoline for the deserialized
// functions, otherwise we'll call the builtin IET for those functions (which
// is not what a user of this flag wants).
pub unsafe fn CreateInterpreterDataForDeserializedCode(
    isolate: *mut Isolate,
    result_sfi: DirectHandle_SharedFunctionInfo,
    log_code_creation: bool,
) {
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(result_sfi.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    if log_code_creation {
        Script::InitLineEnds(isolate, script);
    }
    let mut name =
        Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string());
    if IsString(Script::name(script.op_arrow().op_arrow().op_arrow())) {
        name = Cast_String__Object_Tagged(
            Script::name(script.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
    }
    let name_handle = DirectHandle_String_::new_Tagged_String__Isolate_ptr(name, isolate);
    let mut iter = rt::room!(SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(&raw mut iter, isolate, script.op_deref());
    let mut shared_info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
    while !shared_info.base.is_null() {
        'next: {
            let is_compiled = IsCompiledScope::new_Tagged_SharedFunctionInfo(shared_info, isolate);
            if !is_compiled.is_compiled() {
                break 'next;
            }
            let sfi = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(shared_info, isolate);
            let bytecode = DirectHandle_BytecodeArray::new_Tagged_BytecodeArray(
                SharedFunctionInfo::GetBytecodeArray_Isolate(sfi.op_arrow().op_arrow().op_arrow(), isolate),
                isolate,
            );
            let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
            let interpreter_data = Factory::NewInterpreterData(Isolate::factory(isolate), bytecode, code);
            if SharedFunctionInfo::HasBaselineCode(sfi.op_arrow().op_arrow().op_arrow()) {
                Code::set_bytecode_or_interpreter_data(
                    SharedFunctionInfo::baseline_code(sfi.op_arrow().op_arrow().op_arrow(), kAcquireLoad).op_arrow(),
                    Tagged_5761::new_InterpreterData(interpreter_data.op_deref()),
                    UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::set_interpreter_data(
                    sfi.op_arrow().op_arrow().op_arrow(),
                    isolate,
                    interpreter_data.op_deref(),
                    UPDATE_WRITE_BARRIER,
                );
            }
            if !log_code_creation {
                break 'next;
            }
            let abstract_code = Cast_AbstractCode_Code_DirectHandle(code, SourceLocation::CurrentIfDebug());
            let mut info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                SharedFunctionInfo::StartPosition(sfi.op_arrow().op_arrow().op_arrow()),
                &raw mut info,
                script_offset_flag::kWithOffset,
            );
            let line_num: i32 = info.line_start.wrapping_add(1);
            let column_num: i32 = info.line_end.wrapping_add(1);
            Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                Isolate::logger(isolate),
                log_event_listener_code_tag::kFunction,
                abstract_code,
                sfi,
                DirectHandle_Name::new_String__DirectHandle_String_(name_handle),
                line_num,
                column_num,
            );
        }
        shared_info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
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
        rt::large!(local_isolate, LocalIsolate);
        LocalIsolate::ctor(
            local_isolate,
            (*this).isolate_,
            thread_kind::kBackground,
            Stack::GetCurrentFrameAddress(rt::zeroed!(Stack_PreventNonDefaultParameters), rt::frame_address()),
        );
        let _local_isolate = rt::guard(local_isolate);
        let _unparked_scope = rt::scoped(UnparkedScope::new_LocalIsolate_ptr(local_isolate));
        let mut handle_scope = rt::room!(LocalHandleScope);
        LocalHandleScope::ctor_LocalIsolate_ptr(&raw mut handle_scope, local_isolate);
        let _handle_scope = rt::guard(&raw mut handle_scope);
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
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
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
    result: DirectHandle_SharedFunctionInfo,
    timer: *const ElapsedTimer,
    script_details: *const ScriptDetails,
) {
    let mut trace_event_unique_category_group_enabled413: *const u8 =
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
    let script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
        Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
            SourceLocation::CurrentIfDebug(),
        ),
        isolate,
    );
    // Reset the script details, including host-defined options.
    let mut no_gc = DisallowGarbageCollection::new();
    SetScriptFieldsFromDetails(isolate, script.op_deref(), script_details, &raw mut no_gc);
    let needs_source_positions = Isolate::NeedsSourcePositions(isolate);
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::InitLineEnds(isolate, script);
    }
    let name = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
        if IsString(Script::name(script.op_arrow().op_arrow().op_arrow())) {
            Cast_String__Object_Tagged(
                Script::name(script.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            )
        } else {
            Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string())
        },
        isolate,
    );
    if (*v8_flags.p()).log_function_events.to_bool() {
        if (*v8_flags.p()).log.to_bool() {
            V8FileLogger::FunctionEvent(
                Isolate::v8_file_logger(isolate),
                c"deserialize".as_ptr(),
                Script::id(script.op_arrow().op_arrow().op_arrow()),
                TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(timer)),
                SharedFunctionInfo::StartPosition(result.op_arrow().op_arrow().op_arrow()),
                SharedFunctionInfo::EndPosition(result.op_arrow().op_arrow().op_arrow()),
                name.op_deref(),
            );
        }
    }
    let mut iter = rt::room!(SharedFunctionInfo_ScriptIterator);
    SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(&raw mut iter, isolate, script.op_deref());
    let mut info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
    while !info.base.is_null() {
        'next: {
            if !SharedFunctionInfo::is_compiled(info.op_arrow()) {
                break 'next;
            }
            let shared_info = DirectHandle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::EnsureSourcePositionsAvailable(isolate, shared_info);
            }
            let mut pos_info = Script_PositionInfo::new();
            Script::GetPositionInfo_DirectHandle_Script(
                script,
                SharedFunctionInfo::StartPosition(shared_info.op_arrow().op_arrow().op_arrow()),
                &raw mut pos_info,
                script_offset_flag::kWithOffset,
            );
            let line_num: i32 = pos_info.line.wrapping_add(1);
            let column_num: i32 = pos_info.column.wrapping_add(1);
            Logger::internal_CodeCreateEvent_CodeTag_DirectHandle_AbstractCode_DirectHandle__f2958(
                Isolate::logger(isolate),
                if SharedFunctionInfo::is_toplevel(shared_info.op_arrow().op_arrow().op_arrow()) {
                    log_event_listener_code_tag::kScript
                } else {
                    log_event_listener_code_tag::kFunction
                },
                direct_handle_AbstractCode(
                    SharedFunctionInfo::abstract_code(shared_info.op_arrow().op_arrow().op_arrow(), isolate),
                    isolate,
                ),
                shared_info,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                line_num,
                column_num,
            );
        }
        info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
    }
}

pub static FinalizeDeserialization_trace_event_unique_atomic413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn BaselineBatchCompileIfSparkplugCompiled(isolate: *mut Isolate, script: Tagged_Script) {
    // Here is main thread, we trigger early baseline compilation only in
    // concurrent sparkplug and baseline batch compilation mode which consumes
    // little main thread execution time.
    if (*v8_flags.p()).concurrent_sparkplug.to_bool() && (*v8_flags.p()).baseline_batch_compilation.to_bool() {
        let mut iter = rt::room!(SharedFunctionInfo_ScriptIterator);
        SharedFunctionInfo_ScriptIterator::ctor_Isolate_ptr(&raw mut iter, isolate, script);
        let mut info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
        while !info.base.is_null() {
            if SharedFunctionInfo::cached_tiering_decision(info.op_arrow()) != cached_tiering_decision::kPending
                && CanCompileWithBaseline(isolate, info)
            {
                BaselineBatchCompiler::EnqueueSFI(Isolate::baseline_batch_compiler(isolate), info);
            }
            info = SharedFunctionInfo_ScriptIterator::Next(&raw mut iter);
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
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
        maybe_cached_script: MaybeDirectHandle_Script,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
        if (*v8_flags.p()).stress_background_compile.to_bool() {
            rt::large!(thread, StressOffThreadDeserializeThread);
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
        let mut wrapped_arguments = DirectHandle_FixedArray::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments =
                DirectHandle_FixedArray::new_FixedArray((*script_details).wrapped_arguments.ToHandleChecked());
        }
        let mut sanity_check_result: ScriptCompiler_CachedData_CompatibilityCheckResult =
            ScriptCompiler_CachedData::kSuccess;
        let mut scd = rt::room!(SerializedCodeData);
        SerializedCodeData::FromCachedData(
            &raw mut scd,
            isolate,
            cached_data,
            {
                rt::large!(v_1, SerializedCodeData_SourceHash);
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
        let _scd = rt::guard(&raw mut scd);
        if sanity_check_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(ToString(sanity_check_result)));
            }
            Histogram::AddSample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        if SerializedCodeData::IsEmpty(&raw const scd) {
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        // Deserialize.
        let maybe_result = ObjectDeserializer::DeserializeSharedFunctionInfo(isolate, &raw const scd, source);
        let mut result = DirectHandle_SharedFunctionInfo::new();
        if !maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        // Check whether the newly deserialized data should be merged into an
        // existing Script from the Isolate compilation cache. If so, perform
        // the merge in a single-threaded manner since this deserialization was
        // single-threaded.
        let mut cached_script = DirectHandle_Script::new();
        if maybe_cached_script.ToHandle_Script(&raw mut cached_script) {
            rt::large!(merge, BackgroundMergeTask);
            BackgroundMergeTask::ctor(merge);
            let _merge = rt::guard(merge);
            BackgroundMergeTask::SetUpOnMainThread(merge, isolate, cached_script);
            rt::check!(
                BackgroundMergeTask::HasPendingBackgroundWork(merge),
                V8_Fatal,
                c"merge.HasPendingBackgroundWork()"
            );
            let new_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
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
            result = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
                BackgroundMergeTask::CompleteMergeInForeground(merge, isolate, new_script),
            );
        }
        let script = Cast_Script_HeapObject_Tagged(
            SharedFunctionInfo::script(result.op_arrow().op_arrow().op_arrow()),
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
        MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo_DirectHandle_SharedFunctionInfo(
            HandleScope::CloseAndEscape_SharedFunctionInfo_DirectHandle(&raw mut scope, result),
        )
    }
}

impl OffThreadDeserializeData {
    pub unsafe fn GetOnlyScript(this: *mut Self, heap: *mut LocalHeap) -> DirectHandle_Script {
        let mut previous_persistent_handles = LocalHeap::DetachPersistentHandles(heap);
        let _previous_persistent_handles = rt::guard(&raw mut previous_persistent_handles);
        LocalHeap::AttachPersistentHandles(
            heap,
            unique_ptr_PersistentHandles::new(&raw mut (*this).persistent_handles),
        );
        // Make a non-persistent handle to return.
        let script = direct_handle_Script_Tagged_Script_LocalHeap_ptr_151(
            (*vector_Handle_Script::op_index(&raw mut (*this).scripts, 0)).op_deref(),
            heap,
        );
        unique_ptr_PersistentHandles::op_assign(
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
        let mut scd = rt::room!(SerializedCodeData);
        SerializedCodeData::FromCachedDataWithoutSource(
            &raw mut scd,
            local_isolate,
            cached_data,
            &raw mut (*data).sanity_check_result,
        );
        let _scd = rt::guard(&raw mut scd);
        if (*data).sanity_check_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            return;
        }
        if SerializedCodeData::IsEmpty(&raw const scd) {
            return;
        }
        let local_maybe_result = OffThreadObjectDeserializer::DeserializeSharedFunctionInfo(
            local_isolate,
            &raw const scd,
            &raw mut (*data).scripts,
        );
        (*data).maybe_result =
            LocalHeap::NewPersistentMaybeHandle_3424(LocalIsolate::heap(local_isolate), local_maybe_result);
        unique_ptr_PersistentHandles::op_assign(
            &raw mut (*data).persistent_handles,
            &mut rt::scoped(LocalHeap::DetachPersistentHandles(LocalIsolate::heap(local_isolate))).0,
        );
    }

    pub unsafe fn NotifySourceTextAvailable(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *const AlignedCachedData,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Only check the source hash against the immutable cached_data header and
        // write the main-thread-only data->source_sanity_check_result field here. Do
        // not read/write data->sanity_check_result or mutate cached_data->Reject(),
        // as StartDeserializeOffThread may still be running concurrently on a
        // background thread. Full rejection and histogram reporting happen in
        // FinishOffThreadDeserialize.
        let mut scd = rt::room!(SerializedCodeData);
        SerializedCodeData::ctor(&raw mut scd, cached_data);
        let _scd = rt::guard(&raw mut scd);
        let sanity_check_result =
            SerializedCodeData::SanityCheckJustSource_Isolate_ptr(&raw const scd, isolate, source, script_details);
        (*data).source_sanity_check_result =
            optional_CompatibilityCheckResult::new_CompatibilityCheckResult_ref_0(sanity_check_result);
        sanity_check_result as i32 == ScriptCompiler_CachedData::kSuccess as i32
    }

    pub unsafe fn FinishOffThreadDeserialize(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *mut AlignedCachedData,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
        background_merge_task: *mut BackgroundMergeTask,
    ) -> MaybeDirectHandle_SharedFunctionInfo {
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
        let mut scd = rt::room!(SerializedCodeData);
        SerializedCodeData::FromPartiallySanityCheckedCachedData(
            &raw mut scd,
            isolate,
            cached_data,
            data,
            source,
            script_details,
            &raw mut sanity_check_result,
        );
        let _scd = rt::guard(&raw mut scd);
        if sanity_check_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(ToString(sanity_check_result)));
            }
            Histogram::AddSample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        let mut result = Handle_SharedFunctionInfo::new();
        if !(*data).maybe_result.ToHandle_SharedFunctionInfo(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if (*v8_flags.p()).profile_deserialization.to_bool() {
                PrintF(c"[Off-thread deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle_SharedFunctionInfo::new();
        }
        result = handle_SharedFunctionInfo(result.op_deref(), isolate);
        if !background_merge_task.is_null() && BackgroundMergeTask::HasPendingForegroundWork(background_merge_task) {
            let new_script =
                DirectHandle_Script::new_Script(*vector_Handle_Script::op_index(&raw mut (*data).scripts, 0));
            result = BackgroundMergeTask::CompleteMergeInForeground(background_merge_task, isolate, new_script);
        } else {
            let result_script = DirectHandle_Script::new_Tagged_Script_Isolate_ptr(
                Cast_Script_HeapObject_Tagged(
                    SharedFunctionInfo::script(result.op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            rt::check!(
                HeapLayout::InReadOnlySpace(Script::source(result_script.op_arrow().op_arrow().op_arrow()).base),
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
                Script::set_deserialized(script.op_arrow().op_arrow(), true);
                BaselineBatchCompileIfSparkplugCompiled(isolate, script.op_deref());
                list = WeakArrayList::AddToEnd(
                    isolate,
                    list,
                    MaybeObjectDirectHandle::Weak(DirectHandle_Object::new_Script(script)),
                );
            }
            Heap::SetRootScriptList(
                Isolate::heap(isolate),
                Tagged_Object::new_TaggedImpl_1_usize(list.op_deref().base.base),
            );
        }
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            PrintF(c"[Finishing off-thread deserialize from %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        FinalizeDeserialization(
            isolate,
            DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(result),
            &raw const timer,
            script_details,
        );
        MaybeDirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(
            HandleScope::CloseAndEscape_SharedFunctionInfo_Handle(&raw mut scope, result),
        )
    }
}

impl SerializedCodeData {
    pub unsafe fn ctor_vector_u8_ptr(
        this: *mut Self,
        untrusted_payload: *const vector_u8,
        external_references_payload: *const vector_u8,
        trusted_payload: *const vector_u8,
        cs: *const CodeSerializer,
    ) {
        let made_1 = SerializedData::new();
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 21usize);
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
        if result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            return result;
        }
        Self::SanityCheckJustSource(this, expected_source_hash)
    }

    pub unsafe fn SanityCheckJustSource_Isolate_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
    ) -> ScriptCompiler_CachedData_CompatibilityCheckResult {
        let mut wrapped_arguments = DirectHandle_FixedArray::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments =
                DirectHandle_FixedArray::new_FixedArray((*script_details).wrapped_arguments.ToHandleChecked());
        }
        Self::SanityCheckJustSource(this, {
            rt::large!(v_1, SerializedCodeData_SourceHash);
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
        let max_payload_length: u32 = (*this).base.size_.wrapping_sub(Self::kHeaderSize);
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
        rt::large!(v_1, SerializedCodeData_SourceHash);
        SerializedCodeData_SourceHash::ctor(v_1, (*this).base.data_.offset(Self::kSourceHashOffset as isize));
        *v_1
    }
}

pub unsafe fn HashString(ctx: *mut sha256_state_st, isolate: *mut Isolate, mut string: DirectHandle_String_) {
    string = String_::Flatten_String__DirectHandle(isolate, string, allocation_type::kYoung);
    let no_gc = DisallowGarbageCollection::new();
    let mut length = String_::length(string.op_arrow().op_arrow().op_arrow());
    SHA256_Update(ctx, &raw mut length as *const rt::c_void, size_of::<u32>());
    let mut access_guard = SharedStringAccessGuardIfNeeded::new_Isolate_ptr(isolate);
    let _access_guard = rt::guard(&raw mut access_guard);
    let mut flat = rt::room!(String__FlatContent);
    String_::GetFlatContent_SharedStringAccessGuardIfNeeded_ref(
        &raw mut flat,
        string.op_arrow().op_arrow().op_arrow(),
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
        source: DirectHandle_String_,
        wrapped_arguments: DirectHandle_FixedArray,
        origin_options: ScriptOriginOptions,
        isolate: *mut Isolate,
    ) {
        if (*v8_flags.p()).code_cache_source_hash_sha256.to_bool() {
            rt::large!(ctx, sha256_state_st);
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
                let mut argc = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                    &raw const (*wrapped_arguments.op_arrow().op_arrow().op_arrow()).base.base,
                ));
                SHA256_Update(ctx, &raw mut argc as *const rt::c_void, size_of::<u32>());
                let mut i: u32 = 0;
                while i < argc {
                    let arg = DirectHandle_String_::new_Tagged_String__Isolate_ptr(
                        Cast_String__Object_Tagged(
                            TaggedArrayBase_FixedArray_Object::get(
                                wrapped_arguments.op_arrow().op_arrow().op_arrow()
                                    as *const TaggedArrayBase_FixedArray_Object,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        ),
                        isolate,
                    );
                    HashString(ctx, isolate, arg);
                    i = i.wrapping_add(1);
                }
            }
            HashString(ctx, isolate, source);
            SHA256_Final(array_u8_32::data(&raw mut (*this).data_), ctx);
        } else {
            array_u8_32::fill(&raw mut (*this).data_, &0);
            let mut hash: u32 = 0;
            hash = BitField_u32_0_29::update(hash, String_::length(source.op_arrow().op_arrow().op_arrow()));
            hash = BitField_bool_29_1::update(hash, !wrapped_arguments.is_null());
            hash = BitField_bool_30_1::update(hash, origin_options.IsModule());
            WriteLittleEndianValue_u32(array_u8_32::data(&raw mut (*this).data_) as usize, hash);
        }
    }
}

impl SerializedCodeData {
    // Return ScriptData object and relinquish ownership over it to the caller.
    pub unsafe fn GetScriptData(this: *mut Self) -> *mut AlignedCachedData {
        let result: *mut AlignedCachedData = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
        AlignedCachedData::ctor(result, (*this).base.data_, (*this).base.size_ as i32);
        AlignedCachedData::AcquireDataOwnership(result);
        (*this).base.owns_data_ = false;
        (*this).base.data_ = std::ptr::null_mut::<u8>();
        result
    }

    pub unsafe fn UntrustedPayload(this: *const Self) -> Vector_const_u8 {
        let trusted_length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        let payload =
            (*this).base.data_.offset(Self::kHeaderSize as isize).offset(trusted_length as isize) as *const u8;
        let length: u32 =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kPayloadLengthOffset)
                .wrapping_sub(trusted_length);
        Vector_const_u8::new_u8_ptr(payload, length as usize)
    }

    pub unsafe fn TrustedPayload(this: *const Self) -> Vector_const_u8 {
        let payload = (*this).base.data_.offset(Self::kHeaderSize as isize) as *const u8;
        let length =
            SerializedData::GetHeaderValue(this as *const SerializedData, SerializedData::kTrustedPayloadLengthOffset);
        Vector_const_u8::new_u8_ptr(payload, length as usize)
    }
}

impl CodeSerializer {
    // static
    pub unsafe fn UntrustedPayloadForTesting(cache: Vector_const_u8) -> Vector_const_u8 {
        SerializedCodeData::UntrustedPayload(
            &rt::scoped(SerializedCodeData::new_u8_ptr(
                cache.begin(),
                checked_cast_i32_CheckOnFailure_usize(cache.size()),
            ))
            .0,
        )
    }

    // static
    pub unsafe fn WithUntrustedPayloadForTesting(
        ret: *mut vector_u8,
        header_and_trusted_section: Vector_const_u8,
        untrusted: Vector_const_u8,
    ) {
        vector_u8::ctor_const_u8_ptr_0(ret, header_and_trusted_section.begin(), header_and_trusted_section.end());
        let _result = rt::guard(ret);
        vector_u8::insert_const_u8_ptr_0(
            ret,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
            untrusted.begin(),
            untrusted.end(),
        );
        // Pad like Serializer::Pad: GetUint30 always reads 4 bytes, so a stream
        // needs 3 bytes after its last operand even if it is already aligned.
        vector_u8::insert_usize(
            ret,
            __wrap_iter_const_u8_ptr::new_u8_ptr_0(vector_u8::end(ret)),
            size_of::<i32>() - 1,
            &SerializerDeserializer::kNop,
        );
        while !IsAligned_usize_isize(vector_u8::size(ret), kPointerAlignment) {
            vector_u8::__Cr_push_back_u8_ref_069f1(ret, &mut SerializerDeserializer::kNop);
        }
        let mut scd = SerializedCodeData::new_u8_ptr(
            vector_u8::data(ret),
            checked_cast_i32_CheckOnFailure_usize(vector_u8::size(ret)),
        );
        let _scd = rt::guard(&raw mut scd);
        SerializedData::SetHeaderValue(
            &raw mut scd.base,
            SerializedData::kPayloadLengthOffset,
            checked_cast_u32_CheckOnFailure_usize(
                vector_u8::size(ret).wrapping_sub(SerializedCodeData::kHeaderSize as usize),
            ),
        );
        _result.forget();
    }
}

impl SerializedCodeData {
    pub unsafe fn ctor(this: *mut Self, data: *const AlignedCachedData) {
        let made_1 =
            SerializedData::new_u8_ptr(AlignedCachedData::data(data) as *mut u8, AlignedCachedData::length(data));
        rt::copy_bytes(this as *mut u8, &raw const made_1 as *const u8, 21usize);
        (*this).base.vptr = &raw const SerializedCodeData_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn FromCachedData(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        expected_source_hash: SerializedCodeData_SourceHash,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        let mut scd = rt::room!(Self);
        Self::ctor(&raw mut scd, cached_data);
        let _scd = rt::guard(&raw mut scd);
        *rejection_result = Self::SanityCheck(
            &raw const scd,
            Snapshot::ExtractReadOnlySnapshotChecksum(Isolate::snapshot_blob(isolate)),
            expected_source_hash,
        );
        if *rejection_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(&raw mut scd);
    }

    pub unsafe fn FromCachedDataWithoutSource(
        ret: *mut Self,
        local_isolate: *mut LocalIsolate,
        cached_data: *mut AlignedCachedData,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        let mut scd = rt::room!(Self);
        Self::ctor(&raw mut scd, cached_data);
        let _scd = rt::guard(&raw mut scd);
        *rejection_result = Self::SanityCheckWithoutSource(
            &raw const scd,
            Snapshot::ExtractReadOnlySnapshotChecksum(LocalIsolate::snapshot_blob(local_isolate)),
        );
        if *rejection_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(&raw mut scd);
    }

    pub unsafe fn FromPartiallySanityCheckedCachedData(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        data: *const OffThreadDeserializeData,
        source: DirectHandle_String_,
        script_details: *const ScriptDetails,
        rejection_result: *mut ScriptCompiler_CachedData_CompatibilityCheckResult,
    ) {
        // The previous call to FromCachedDataWithoutSource may have already rejected
        // the cached data, so reuse the previous rejection result if it's not a
        // success.
        *rejection_result = (*data).sanity_check_result;
        if *rejection_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        let mut scd = rt::room!(Self);
        Self::ctor(&raw mut scd, cached_data);
        let _scd = rt::guard(&raw mut scd);
        if (*data).source_sanity_check_result.base.base.base.base.base.has_value() {
            *rejection_result =
                *optional_CompatibilityCheckResult::op_deref(&raw const (*data).source_sanity_check_result);
        } else {
            *rejection_result =
                Self::SanityCheckJustSource_Isolate_ptr(&raw const scd, isolate, source, script_details);
        }
        if *rejection_result as i32 != ScriptCompiler_CachedData::kSuccess as i32 {
            AlignedCachedData::Reject(cached_data);
            *ret = Self::new_u8_ptr(std::ptr::null::<u8>(), 0);
            return;
        }
        *ret = Self::new(&raw mut scd);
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
            DeleteArray_const_u8((*this).data_);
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

// For code cache fuzzing. A copy of a code cache that ends right before an
// inaccessible page, which the sandbox crash filter treats as safe to read.
// Reads outside the sandbox are not part of the attacker model, but the filter
// would still report them, and a truncated or malformed untrusted section
// easily causes small reads past its end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardedCodeCacheForTesting {
    pub memory_: VirtualMemory,
    pub guard_page_: usize,
    pub data_: Vector_const_u8,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeData {
    pub maybe_result: MaybeHandle_SharedFunctionInfo,
    pub scripts: vector_Handle_Script,
    pub persistent_handles: unique_ptr_PersistentHandles,
    pub sanity_check_result: ScriptCompiler_CachedData_CompatibilityCheckResult,
    pub source_sanity_check_result: optional_CompatibilityCheckResult,
}

impl OffThreadDeserializeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            maybe_result: MaybeHandle_SharedFunctionInfo::new(),
            scripts: vector_Handle_Script::new(),
            persistent_handles: unique_ptr_PersistentHandles::new_98e8(),
            sanity_check_result: ScriptCompiler_CachedData::kSuccess,
            source_sanity_check_result: optional_CompatibilityCheckResult::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_PersistentHandles::dtor(&raw mut (*this).persistent_handles);
        vector_Handle_Script::dtor(&raw mut (*this).scripts);
    }

    #[inline]
    pub unsafe fn HasResult(this: *const Self) -> bool { !(*this).maybe_result.base.is_null() }
}

// Wrapper around ScriptData to provide code-serializer-specific functionality.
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
    pub data_: array_u8_32,
}

impl SerializedCodeData_SourceHash {
    pub const kSize: u32 = kSizeOfSha256Digest as u32;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { array_u8_32::data_const(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_u8_32(&raw const (*this).data_, &raw const (*other).data_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, bytes: *const u8) {
        copy_n_const_u8_ptr_usize_u8_ptr_0(bytes, kSizeOfSha256Digest, array_u8_32::data(&raw mut (*this).data_));
    }
}

impl SerializedCodeData {
    // The data header consists of uint32_t-sized entries (except for the 256-bit
    // source hash):
    pub const kVersionHashOffset: u32 = SerializedData::kTrustedPayloadLengthOffset + kUInt32Size as u32;

    pub const kSourceHashOffset: u32 = Self::kVersionHashOffset + kUInt32Size as u32;

    pub const kFlagHashOffset: u32 = (Self::kSourceHashOffset as usize + kSizeOfSha256Digest) as u32;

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
    pub unsafe fn ChecksummedContent(this: *const Self) -> Vector_const_u8 {
        Vector_const_u8::new_u8_ptr(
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

// The external pointer tags that a code cache may contain.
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

    // Slices usually refer to the script source (e.g. debug magic comment
    // values), which is an attached object: off-thread deserialization attaches
    // a placeholder instead of the source.
    #[inline]
    pub unsafe fn SerializeSlicedStringsAsSequentialStrings(this: *const Self) -> bool { true }
}
