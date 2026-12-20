// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot.cc, src/snapshot/snapshot.h

use crate::builtin_definitions::builtin;
use crate::imports::strncmp;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_array_buffer::ArrayBuffer_Allocator;
use crate::include::v8_context::{Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{Isolate_CreateParams, context_dependants};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::{
    ScriptCompiler, ScriptCompiler_CachedData, ScriptCompiler_ConsumeCodeCacheTask, ScriptCompiler_Source,
};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback, SnapshotCreator,
    SnapshotCreator_FunctionCodeHandling, StartupData, snapshot_creator_function_code_handling,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_CppHeap_ec652, unique_ptr_Allocator, unique_ptr_const_i8_array};
use crate::lib::__vector::vector::{
    vector_Handle_SharedFunctionInfo, vector_SerializableContext, vector_SerializeEmbedderFieldsCallback,
    vector_SnapshotData_ptr, vector_Tagged_Context, vector_f64, vector_i32, vector_unique_ptr_CustomSpaceBase,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_Tagged_Context};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memory::{ReadLittleEndianValue_usize, WriteLittleEndianValue_usize};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_usize_249_128b5, base_Vector_02473, base_Vector_d161b};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    AllocationHint, allocation_type, garbage_collection_reason, kInt32Size, kPointerAlignmentMask, kUInt32Size,
};
use crate::src::copies::base::logging::{CmpLTImpl_u32_i32, CmpLTImpl_u32_u32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{EmbedderStackStateScope, Heap, HeapObjectIterator, embedder_stack_state_origin};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_promotion::ReadOnlyPromotion;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{SafepointKind, SafepointScope, safepoint_kind};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_TrustedCast_T_SourceLocation_390_8b37f,
};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::{
    HeapObject, IsArrayList, IsJSFunction_Tagged_HeapObject, IsJSRegExp_Tagged_HeapObject,
    IsNativeContext_Tagged_HeapObject, IsScript_Tagged_HeapObject, IsSharedFunctionInfo_Tagged_HeapObject,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::script::{Script, script_type};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::union::{Union_BytecodeArray_0e2d, Union_Undefined_b0bf};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::context_deserializer::ContextDeserializer;
use crate::src::snapshot::context_serializer::ContextSerializer;
use crate::src::snapshot::read_only_serializer::ReadOnlySerializer;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::Serializer;
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializeEmbedderFieldsCallback};
use crate::src::snapshot::shared_heap_serializer::SharedHeapSerializer;
use crate::src::snapshot::snapshot_data::{SnapshotData, SnapshotData_vtable};
use crate::src::snapshot::snapshot_utils::Checksum;
use crate::src::snapshot::startup_serializer::{SerializedHandleChecker, StartupSerializer};
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::memcopy::CopyBytes;
use crate::src::utils::utils::PrintF;
use crate::src::utils::version::Version;

// The common functionality when building with or without snapshots.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotImpl {
    pub _empty: u8,
}

impl SnapshotImpl {
    #[inline]
    pub unsafe fn GetHeaderValue(data: *const StartupData, offset: u32) -> u32 {
        ReadLittleEndianValue_usize::<u32>(((*data).data as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn SetHeaderValue(data: *mut i8, offset: u32, value: u32) {
        WriteLittleEndianValue_usize::<u32>((data as usize).wrapping_add(offset as usize), value);
    }

    // Snapshot blob layout:
    // [0] number of contexts N
    // [1] rehashability
    // [2] checksum
    // [3] read-only snapshot checksum
    // [4] (64 bytes) version string
    // [5] offset to startup
    // [6] offset to shared heap
    // [7] offset to context 0
    // [8] offset to context 1
    // ...
    // ... offset to context N - 1
    // ... read-only snapshot data (first, for alignment)
    // ... startup snapshot data
    // ... shared heap snapshot data
    // ... context 0 snapshot data
    // ... context 1 snapshot data

    pub const kNumberOfContextsOffset: u32 = 0;

    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub const kRehashabilityOffset: u32 = Self::kNumberOfContextsOffset + kUInt32Size as u32;

    pub const kChecksumOffset: u32 = Self::kRehashabilityOffset + kUInt32Size as u32;

    pub const kReadOnlySnapshotChecksumOffset: u32 = Self::kChecksumOffset + kUInt32Size as u32;

    pub const kVersionStringOffset: u32 = Self::kReadOnlySnapshotChecksumOffset + kUInt32Size as u32;

    pub const kVersionStringLength: u32 = 64;

    pub const kStartupOffsetOffset: u32 = Self::kVersionStringOffset + Self::kVersionStringLength;

    pub const kSharedHeapOffsetOffset: u32 = Self::kStartupOffsetOffset + kUInt32Size as u32;

    pub const kFirstContextOffsetOffset: u32 = Self::kSharedHeapOffsetOffset + kUInt32Size as u32;

    #[inline]
    pub unsafe fn ChecksummedContent(data: *const StartupData) -> base_Vector_d161b<u8> {
        // The hashed region is everything but the header slots up-to-and-including
        // the checksum slot itself.
        // TODO(jgruber): We currently exclude #contexts and rehashability. This
        // seems arbitrary and I think we could shuffle header slot order around to
        // include them, just for consistency.
        let kChecksumStart = Self::kReadOnlySnapshotChecksumOffset;
        base_Vector_d161b::<u8>::new_T_usize(
            (*data).data.offset(kChecksumStart as isize) as *const u8,
            ((*data).raw_size as u32).wrapping_sub(kChecksumStart) as usize,
        )
    }

    /// The read-only snapshot is placed first, right after the header.
    #[inline]
    pub unsafe fn ReadOnlySnapshotOffset(num_contexts: i32) -> u32 {
        ((Self::kFirstContextOffsetOffset.wrapping_add(num_contexts.wrapping_mul(kInt32Size) as u32) as isize)
            .wrapping_add(kPointerAlignmentMask)
            & !kPointerAlignmentMask) as u32
    }

    #[inline]
    pub unsafe fn ContextSnapshotOffsetOffset(index: i32) -> u32 {
        Self::kFirstContextOffsetOffset.wrapping_add(index.wrapping_mul(kInt32Size) as u32)
    }
}

pub unsafe fn MaybeDecompress(ret: *mut SnapshotData, isolate: *mut Isolate, snapshot_data: base_Vector_d161b<u8>) {
    *ret = SnapshotData::new(snapshot_data);
}

impl Snapshot {
    // ---------------- Helper methods ------------------------------------------

    pub unsafe fn HasContextSnapshot(isolate: *mut Isolate, index: usize) -> bool {
        // Do not use snapshots if the isolate is used to create snapshots.
        let blob = Isolate::snapshot_blob(isolate);
        if blob.is_null() {
            return false;
        }
        if (*blob).data.is_null() {
            return false;
        }
        let num_contexts = SnapshotImpl::ExtractNumContexts(blob) as usize;
        index < num_contexts
    }

    pub unsafe fn VersionIsValid(data: *const StartupData) -> bool {
        rt::local!(version, [i8; SnapshotImpl::kVersionStringLength as usize]);
        rt::memset_inline(version as *mut rt::c_void, 0i32, SnapshotImpl::kVersionStringLength as usize);
        let _cmp = CmpLTImpl_u32_u32(
            SnapshotImpl::kVersionStringOffset + SnapshotImpl::kVersionStringLength,
            (*data).raw_size as u32,
        );
        rt::check!(_cmp, V8_Fatal, c"SnapshotImpl::kVersionStringOffset + SnapshotImpl::kVersionStringLength < static_cast<uint32_t>(data->raw_size)");
        Version::GetString(base_Vector_02473::<i8>::new_T_usize(
            version as *mut i8,
            SnapshotImpl::kVersionStringLength as usize,
        ));
        strncmp(
            version as *const i8,
            (*data).data.offset(SnapshotImpl::kVersionStringOffset as isize),
            SnapshotImpl::kVersionStringLength as usize,
        ) == 0
    }

    // ---------------- Deserialization -----------------------------------------

    /// Initialize the Isolate from the internal snapshot. Returns false if no
    /// snapshot could be found.
    pub unsafe fn Initialize(isolate: *mut Isolate) -> bool {
        if !Isolate::snapshot_available(isolate) {
            return false;
        }
        let blob = Isolate::snapshot_blob(isolate);
        SnapshotImpl::CheckVersion(blob);
        if Self::ShouldVerifyChecksum(blob) {
            rt::check!(Self::VerifyChecksum(blob), V8_Fatal, c"VerifyChecksum(blob)");
        }
        let startup_data = SnapshotImpl::ExtractStartupData(blob);
        let read_only_data = SnapshotImpl::ExtractReadOnlyData(blob);
        let shared_heap_data = SnapshotImpl::ExtractSharedHeapData(blob);
        rt::local!(startup_snapshot_data, SnapshotData);
        MaybeDecompress(startup_snapshot_data, isolate, startup_data);
        let _startup_snapshot_data = rt::guard(startup_snapshot_data);
        rt::local!(read_only_snapshot_data, SnapshotData);
        MaybeDecompress(read_only_snapshot_data, isolate, read_only_data);
        let _read_only_snapshot_data = rt::guard(read_only_snapshot_data);
        rt::local!(shared_heap_snapshot_data, SnapshotData);
        MaybeDecompress(shared_heap_snapshot_data, isolate, shared_heap_data);
        let _shared_heap_snapshot_data = rt::guard(shared_heap_snapshot_data);
        Isolate::InitWithSnapshot(
            isolate,
            startup_snapshot_data,
            read_only_snapshot_data,
            shared_heap_snapshot_data,
            Self::ExtractRehashability(blob),
        )
    }

    /// Create a new context using the internal context snapshot.
    pub unsafe fn NewContextFromSnapshot(
        isolate: *mut Isolate,
        global_proxy: DirectHandle<JSGlobalProxy>,
        context_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        if !Isolate::snapshot_available(isolate) {
            return MaybeDirectHandle::<Context>::new_T_259::<Context>(DirectHandle::<Context>::new());
        }
        let blob = Isolate::snapshot_blob(isolate);
        let can_rehash = Self::ExtractRehashability(blob);
        let context_data = SnapshotImpl::ExtractContextData(blob, context_index as u32);
        rt::local!(snapshot_data, SnapshotData);
        MaybeDecompress(snapshot_data, isolate, context_data);
        let _snapshot_data = rt::guard(snapshot_data);
        ContextDeserializer::DeserializeContext(
            isolate,
            snapshot_data,
            context_index,
            can_rehash,
            global_proxy,
            embedder_fields_deserializer,
        )
    }

    pub unsafe fn ClearReconstructableDataForSerialization(isolate: *mut Isolate, clear_recompilable_data: bool) {
        // Clear SFIs and JSRegExps.

        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            let mut sfis_to_clear = vector_Handle_SharedFunctionInfo::new();
            let _sfis_to_clear = rt::guard(&raw mut sfis_to_clear);
            {
                rt::local!(it, HeapObjectIterator);
                HeapObjectIterator::ctor(it, Isolate::heap(isolate), HeapObjectIterator::kNoFiltering);
                let _it = rt::guard(it);
                let mut o = HeapObjectIterator::Next(it);
                while !o.is_null() {
                    'next: {
                        if clear_recompilable_data && IsSharedFunctionInfo_Tagged_HeapObject(o) {
                            let shared = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                                o,
                                SourceLocation::CurrentIfDebug(),
                            );
                            if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow()))
                                && Script::type_(
                                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                                        SharedFunctionInfo::script(shared.op_arrow()),
                                        SourceLocation::CurrentIfDebug(),
                                    )
                                    .op_arrow(),
                                ) == script_type::kExtension
                            {
                                // Don't clear extensions, they cannot be recompiled.
                                break 'next;
                            }
                            if SharedFunctionInfo::CanDiscardCompiled(
                                shared.op_arrow(),
                                std::ptr::null_mut::<internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>>(
                                ),
                            ) {
                                vector_Handle_SharedFunctionInfo::emplace_back_T_Isolate_ptr_ref_1091(
                                    &raw mut sfis_to_clear,
                                    shared,
                                    isolate,
                                );
                            }
                        } else if IsJSRegExp_Tagged_HeapObject(o) {
                            let regexp = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSRegExp>(
                                o,
                                SourceLocation::CurrentIfDebug(),
                            );
                            if JSRegExp::has_data(regexp.op_arrow()) {
                                let data = JSRegExp::data(regexp.op_arrow(), IsolateForSandbox::new_Isolate(isolate));
                                if RegExpData::HasCompiledCode(data.op_arrow()) {
                                    IrRegExpData::DiscardCompiledCodeForSerialization(
                                        internal_TrustedCast_T_SourceLocation_390_8b37f::<RegExpData, IrRegExpData>(
                                            data,
                                            SourceLocation::CurrentIfDebug(),
                                        )
                                        .op_arrow(),
                                    );
                                }
                            }
                        }
                    }
                    o = HeapObjectIterator::Next(it);
                }
            }
            // Clear the cached js-to-wasm wrappers.
            Heap::SetJSToWasmWrappers(
                Isolate::heap(isolate),
                Heap::empty_protected_weak_fixed_array(Isolate::heap(isolate)),
            );
            // Must happen after heap iteration since SFI::DiscardCompiled may allocate.
            let mut begin_1 = vector_Handle_SharedFunctionInfo::begin(&raw mut sfis_to_clear);
            let end_1 = vector_Handle_SharedFunctionInfo::end(&raw mut sfis_to_clear);
            while !__Cr_op_eq_T_T_bc68b::<Handle<SharedFunctionInfo>>(begin_1, end_1) {
                let shared = DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(*begin_1.op_deref());
                if SharedFunctionInfo::CanDiscardCompiled(
                    shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    std::ptr::null_mut::<internal_Tagged_351e1<Union_BytecodeArray_0e2d, Tagged_HeapObject>>(),
                ) {
                    SharedFunctionInfo::DiscardCompiled(isolate, shared);
                }
                __wrap_iter::<*mut Handle<SharedFunctionInfo>>::__Cr_op_inc_0be8d(&raw mut begin_1);
            }
        }
        // Clear JSFunctions.
        {
            rt::local!(it, HeapObjectIterator);
            HeapObjectIterator::ctor(it, Isolate::heap(isolate), HeapObjectIterator::kNoFiltering);
            let _it_2 = rt::guard(it);
            let mut o = HeapObjectIterator::Next(it);
            while !o.is_null() {
                'next: {
                    if !IsJSFunction_Tagged_HeapObject(o) {
                        break 'next;
                    }
                    let fun = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    );
                    JSFunction::CompleteInobjectSlackTrackingIfActive(fun.op_arrow(), isolate);
                    let shared = JSFunction::shared(fun.op_arrow());
                    if IsScript_Tagged_HeapObject(SharedFunctionInfo::script(shared.op_arrow()))
                        && Script::type_(
                            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                                SharedFunctionInfo::script(shared.op_arrow()),
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                        ) == script_type::kExtension
                    {
                        // Don't clear extensions, they cannot be recompiled.
                        break 'next;
                    }
                    // Also, clear out feedback vectors and recompilable code.
                    if JSFunction::CanDiscardCompiled(fun.op_arrow(), IsolateForSandbox::new_Isolate(isolate)) {
                        JSFunction::UpdateCode(
                            fun.op_arrow(),
                            isolate,
                            Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy)
                                .internal_op_deref_const_a21ff(),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                    if !IsUndefined_Tagged_HeapObject(
                        FeedbackCell::value(JSFunction::raw_feedback_cell(fun.op_arrow()).op_arrow()).base,
                    ) {
                        FeedbackCell::set_value(
                            JSFunction::raw_feedback_cell(fun.op_arrow()).op_arrow(),
                            internal_Tagged_351e1::<Union_Undefined_b0bf, Tagged_HeapObject>::internal_new_T_674_75701::<
                                Undefined,
                            >(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
                            UPDATE_WRITE_BARRIER,
                        );
                    }
                }
                o = HeapObjectIterator::Next(it);
            }
        }
        // PendingOptimizeTable also contains BytecodeArray, we need to clear the
        // recompilable code same as above.
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Heap::SetFunctionsMarkedForManualOptimization(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        Heap::SetFunctionsMarkedForDisabledEagerInlining(
            Isolate::heap(isolate),
            Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base),
        );
        {
            // Check if there are any asm.js / wasm functions on the heap.
            // These cannot be serialized due to restrictions with the js-to-wasm
            // wrapper. A tiered-up wrapper would have to be replaced with a generic
            // wrapper which isn't supported. For asm.js there also isn't any support
            // for the generic wrapper at all.
            rt::local!(it, HeapObjectIterator);
            HeapObjectIterator::ctor(it, Isolate::heap(isolate), HeapObjectIterator::kFilterUnreachable);
            let _it_3 = rt::guard(it);
            let mut o = HeapObjectIterator::Next(it);
            while !o.is_null() {
                if IsJSFunction_Tagged_HeapObject(o) {
                    let fun = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSFunction>(
                        o,
                        SourceLocation::CurrentIfDebug(),
                    );
                    if SharedFunctionInfo::HasWasmExportedFunctionData(
                        JSFunction::shared(fun.op_arrow()).op_arrow(),
                        IsolateForSandbox::new_Isolate(isolate),
                    ) {
                        rt::fatal!(V8_Fatal, c"Exported WebAssembly functions are not supported in snapshots");
                    }
                }
                o = HeapObjectIterator::Next(it);
            }
        }
    }

    pub unsafe fn SerializeDeserializeAndVerifyForTesting(
        isolate: *mut Isolate,
        default_context: DirectHandle<Context>,
    ) {
        let mut auto_delete_serialized_data = unique_ptr_const_i8_array::__Cr_new_435_25e41();
        let _auto_delete_serialized_data = rt::guard(&raw mut auto_delete_serialized_data);
        Heap::CollectAllAvailableGarbage(Isolate::heap(isolate), garbage_collection_reason::kSnapshotCreator);
        // Test serialization.
        let mut serialized_data: StartupData;
        {
            let safepoint_kind: SafepointKind =
                if Isolate::has_shared_space(isolate) { safepoint_kind::kGlobal } else { safepoint_kind::kIsolate };
            rt::local!(safepoint_scope, SafepointScope);
            SafepointScope::ctor(safepoint_scope, isolate, safepoint_kind);
            let _safepoint_scope = rt::guard(safepoint_scope);
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let flags = Flags::<u32, u32>::base_new_T_8f479(
                Self::kAllowUnknownExternalReferencesForTesting
                    | Self::kAllowActiveIsolateForTesting
                    | Self::kReconstructReadOnlyAndSharedObjectCachesForTesting,
            );
            rt::local!(contexts, vector_Tagged_Context);
            vector_Tagged_Context::__Cr_ctor_T_494ed(
                contexts,
                initializer_list_Tagged_Context {
                    __begin_: &[default_context.internal_op_deref_const_6bcd5()]
                        as *const [internal_Tagged_c3d49<Context, Tagged_HeapObject>; 1]
                        as *const internal_Tagged_c3d49<Context, Tagged_HeapObject>,
                    __size_: 1,
                },
            );
            let _contexts = rt::guard(contexts);
            rt::local!(callbacks, vector_SerializeEmbedderFieldsCallback);
            vector_SerializeEmbedderFieldsCallback::__Cr_ctor_T_494ed(
                callbacks,
                initializer_list::<SerializeEmbedderFieldsCallback> {
                    __begin_: &[SerializeEmbedderFieldsCallback::new(
                        SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                        SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                        SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                    )] as *const [SerializeEmbedderFieldsCallback; 1]
                        as *const SerializeEmbedderFieldsCallback,
                    __size_: 1,
                },
            );
            let _callbacks = rt::guard(callbacks);
            serialized_data = Self::Create(isolate, contexts, callbacks, safepoint_scope, &raw const no_gc, flags);
            unique_ptr_const_i8_array::__Cr_reset_T_558_6a555(
                &raw mut auto_delete_serialized_data,
                serialized_data.data,
            );
        }
        // The shared heap is verified on Heap teardown, which performs a global
        // safepoint. Both isolate and new_isolate are running in the same thread, so
        // park isolate before running new_isolate to avoid deadlock.
        LocalIsolate::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_7a0b2(
            Isolate::main_thread_local_isolate(isolate),
            Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda { serialized_data: &raw mut serialized_data },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda {
    pub serialized_data: *mut StartupData,
}

impl Snapshot_SerializeDeserializeAndVerifyForTesting_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Test deserialization.
        let new_isolate = Isolate::New();
        let mut array_buffer_allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        let _array_buffer_allocator = rt::guard(&raw mut array_buffer_allocator);
        {
            // Set serializer_enabled() to not install extensions and experimental
            // natives on the new isolate.
            // TODO(v8:10416): This should be a separate setting on the isolate.
            Isolate::enable_serializer(new_isolate);
            Isolate::Enter(new_isolate);
            Isolate::set_snapshot_blob(new_isolate, (*this).serialized_data);
            Isolate::set_array_buffer_allocator(new_isolate, array_buffer_allocator.get());
            rt::check!(Snapshot::Initialize(new_isolate), V8_Fatal, c"Snapshot::Initialize(new_isolate)");
            let _scope = rt::scoped(HandleScope::new(new_isolate));
            let new_native_context = DirectHandle::<Context>::new_T_669::<NativeContext>(
                Bootstrapper::CreateEnvironmentForTesting(Isolate::bootstrapper(new_isolate)),
            );
            rt::check!(
                IsNativeContext_Tagged_HeapObject(new_native_context.internal_op_deref_const_6bcd5().base),
                V8_Fatal,
                c"IsNativeContext(*new_native_context)"
            );
        }
        Isolate::Exit(new_isolate);
        Isolate::Delete(new_isolate);
    }
}

impl Snapshot {
    /// Serializes the given isolate and contexts. Each context may have an
    /// associated callback to serialize internal fields. The default context must
    /// be passed at index 0.
    pub unsafe fn Create(
        isolate: *mut Isolate,
        contexts: *mut vector_Tagged_Context,
        embedder_fields_serializers: *const vector_SerializeEmbedderFieldsCallback,
        safepoint_scope: *const SafepointScope,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        mut flags: Flags<u32, u32>,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled412 =
            Acquire_Load_isize(Snapshot_Create_trace_event_unique_atomic412.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled412.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled412 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8".as_ptr()
            );
            Release_Store_isize(
                Snapshot_Create_trace_event_unique_atomic412.p(),
                trace_event_unique_category_group_enabled412 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer412 = ScopedTracer::new();
        let _trace_event_unique_tracer412 = rt::guard(&raw mut trace_event_unique_tracer412);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled412 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled412,
                c"V8.SnapshotCreate".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer412,
                trace_event_unique_category_group_enabled412,
                c"V8.SnapshotCreate".as_ptr(),
                h,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        Flags::<u32, u32>::base_op_or_assign_T_1775b(&raw mut flags, Self::kAllowSerializingAllTrustedObjects);
        let num_contexts = vector_Tagged_Context::size(contexts) as i32;
        let profile = (*v8_flags.p()).profile_deserialization.to_bool();
        let mut timer = ElapsedTimer::new();
        let mut ro_ms: f64 = 0.0;
        let mut startup_ms: f64 = 0.0;
        let mut shared_heap_ms: f64 = 0.0;
        rt::local!(context_ms, vector_f64);
        vector_f64::__Cr_ctor_usize_T_653eb(context_ms, num_contexts as usize, &0.0);
        let _context_ms = rt::guard(context_ms);
        if profile {
            ElapsedTimer::Start(&raw mut timer);
        }
        rt::local!(read_only_serializer, ReadOnlySerializer);
        ReadOnlySerializer::ctor(read_only_serializer, isolate, flags);
        let _read_only_serializer = rt::guard(read_only_serializer);
        ReadOnlySerializer::Serialize(read_only_serializer);
        if profile {
            ro_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
        }
        // TODO(v8:6593): generalize rehashing, and remove this flag.
        let mut can_be_rehashed = RootsSerializer::can_be_rehashed(read_only_serializer as *const RootsSerializer);
        rt::local!(shared_heap_serializer, SharedHeapSerializer);
        SharedHeapSerializer::ctor(shared_heap_serializer, isolate, flags);
        let _shared_heap_serializer = rt::guard(shared_heap_serializer);
        if profile {
            ElapsedTimer::Restart(&raw mut timer);
        }
        rt::local!(startup_serializer, StartupSerializer);
        StartupSerializer::ctor(startup_serializer, isolate, flags, shared_heap_serializer);
        let _startup_serializer = rt::guard(startup_serializer);
        StartupSerializer::SerializeStrongReferences(startup_serializer, no_gc);
        if profile {
            startup_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
        }
        // Serialize each context with a new serializer.
        let mut context_snapshots = vector_SnapshotData_ptr::new();
        let _context_snapshots = rt::guard(&raw mut context_snapshots);
        vector_SnapshotData_ptr::__Cr_reserve_usize_4df19(&raw mut context_snapshots, num_contexts as usize);
        let mut context_allocation_sizes = vector_i32::new();
        let _context_allocation_sizes = rt::guard(&raw mut context_allocation_sizes);
        for i in 0..num_contexts {
            if profile {
                ElapsedTimer::Restart(&raw mut timer);
            }
            rt::local!(context_serializer, ContextSerializer);
            ContextSerializer::ctor(
                context_serializer,
                isolate,
                flags,
                startup_serializer,
                *vector_SerializeEmbedderFieldsCallback::op_index_const(embedder_fields_serializers, i as usize),
            );
            let _context_serializer = rt::guard(context_serializer);
            ContextSerializer::Serialize(
                context_serializer,
                vector_Tagged_Context::__Cr_at_usize_ca7ed(contexts, i as usize),
                no_gc,
            );
            can_be_rehashed = can_be_rehashed && ContextSerializer::can_be_rehashed(context_serializer);
            let p_2 = rt::operator_new(size_of::<SnapshotData>()) as *mut SnapshotData;
            SnapshotData::ctor(p_2, context_serializer as *const Serializer);
            vector_SnapshotData_ptr::__Cr_push_back_T_780bf(&raw mut context_snapshots, p_2);
            if profile {
                *vector_f64::op_index(context_ms, i as usize) =
                    TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            }
            if (*v8_flags.p()).serialization_statistics.to_bool() {
                vector_i32::__Cr_push_back_T_780bf(
                    &raw mut context_allocation_sizes,
                    Serializer::TotalAllocationSize(context_serializer as *const Serializer),
                );
            }
        }
        if profile {
            ElapsedTimer::Restart(&raw mut timer);
        }
        StartupSerializer::SerializeWeakReferencesAndDeferred(startup_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(startup_serializer as *const RootsSerializer);
        StartupSerializer::CheckNoDirtyFinalizationRegistries(startup_serializer);
        if profile {
            startup_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            ElapsedTimer::Restart(&raw mut timer);
        }
        SharedHeapSerializer::FinalizeSerialization(shared_heap_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(shared_heap_serializer as *const RootsSerializer);
        if profile {
            shared_heap_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
        }
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            // The shared heap snapshot can be empty, no problem.
            // DCHECK_NE(shared_heap_serializer.TotalAllocationSize(), 0);
            let mut per_isolate_allocation_size =
                Serializer::TotalAllocationSize(startup_serializer as *const Serializer);
            let per_process_allocation_size =
                Serializer::TotalAllocationSize(read_only_serializer as *const Serializer);
            // TODO(jgruber): At snapshot-generation time we don't know whether the
            // shared heap snapshot will actually be shared at runtime, or if it will
            // be deserialized into each isolate. Conservatively account to per-isolate
            // memory here.
            per_isolate_allocation_size = per_isolate_allocation_size
                .wrapping_add(Serializer::TotalAllocationSize(shared_heap_serializer as *const Serializer));
            // These prints must match the regexp in test/memory/Memory.json
            PrintF(c"Deserialization will allocate:\n".as_ptr(), rt::va!());
            PrintF(c"%10d bytes per process\n".as_ptr(), rt::va!(per_process_allocation_size));
            PrintF(c"%10d bytes per isolate\n".as_ptr(), rt::va!(per_isolate_allocation_size));
            for i in 0..num_contexts {
                PrintF(
                    c"%10d bytes per context #%d\n".as_ptr(),
                    rt::va!(*vector_i32::op_index(&raw mut context_allocation_sizes, i as usize), i),
                );
            }
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        if profile {
            ElapsedTimer::Restart(&raw mut timer);
        }
        rt::local!(read_only_snapshot, SnapshotData);
        SnapshotData::ctor(read_only_snapshot, read_only_serializer as *const Serializer);
        let _read_only_snapshot = rt::guard(read_only_snapshot);
        if profile {
            ro_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            ElapsedTimer::Restart(&raw mut timer);
        }
        rt::local!(shared_heap_snapshot, SnapshotData);
        SnapshotData::ctor(shared_heap_snapshot, shared_heap_serializer as *const Serializer);
        let _shared_heap_snapshot = rt::guard(shared_heap_snapshot);
        if profile {
            shared_heap_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            ElapsedTimer::Restart(&raw mut timer);
        }
        rt::local!(startup_snapshot, SnapshotData);
        SnapshotData::ctor(startup_snapshot, startup_serializer as *const Serializer);
        let _startup_snapshot = rt::guard(startup_snapshot);
        if profile {
            startup_ms += TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(
                c"[Serializing read-only space (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::RawData(read_only_snapshot).length(), ro_ms),
            );
            PrintF(
                c"[Serializing isolate (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::RawData(startup_snapshot).length(), startup_ms),
            );
            PrintF(
                c"[Serializing shared heap (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::RawData(shared_heap_snapshot).length(), shared_heap_ms),
            );
            for i in 0..num_contexts {
                PrintF(
                    c"[Serializing context #%d (%d bytes) took %0.3f ms]\n".as_ptr(),
                    rt::va!(
                        i,
                        SnapshotData::RawData(*vector_SnapshotData_ptr::op_index(
                            &raw mut context_snapshots,
                            i as usize
                        ))
                        .length(),
                        *vector_f64::op_index(context_ms, i as usize)
                    ),
                );
            }
        }
        let result = SnapshotImpl::CreateSnapshotBlob(
            startup_snapshot,
            read_only_snapshot,
            shared_heap_snapshot,
            &raw const context_snapshots,
            can_be_rehashed,
        );
        let mut begin_1 = vector_SnapshotData_ptr::begin(&raw mut context_snapshots);
        let end_1 = vector_SnapshotData_ptr::end(&raw mut context_snapshots);
        while !__Cr_op_eq_T_T_bc68b::<*mut SnapshotData>(begin_1, end_1) {
            let ptr = *begin_1.op_deref() as *const SnapshotData;
            if !(ptr as *mut SnapshotData).is_null() {
                ((**(ptr as *const *const SnapshotData_vtable)).delete)(ptr as *mut SnapshotData);
            }
            __wrap_iter::<*mut *mut SnapshotData>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        rt::check!(Self::VerifyChecksum(&raw const result), V8_Fatal, c"Snapshot::VerifyChecksum(&result)");
        result
    }
}

pub static Snapshot_Create_trace_event_unique_atomic412: rt::Global<isize> = rt::Global::new(0);

impl SnapshotImpl {
    pub unsafe fn CreateSnapshotBlob(
        startup_snapshot_in: *const SnapshotData,
        read_only_snapshot_in: *const SnapshotData,
        shared_heap_snapshot_in: *const SnapshotData,
        context_snapshots_in: *const vector_SnapshotData_ptr,
        can_be_rehashed: bool,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled538 =
            Acquire_Load_isize(SnapshotImpl_CreateSnapshotBlob_trace_event_unique_atomic538.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled538.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled538 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8".as_ptr()
            );
            Release_Store_isize(
                SnapshotImpl_CreateSnapshotBlob_trace_event_unique_atomic538.p(),
                trace_event_unique_category_group_enabled538 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer538 = ScopedTracer::new();
        let _trace_event_unique_tracer538 = rt::guard(&raw mut trace_event_unique_tracer538);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled538 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled538,
                c"V8.SnapshotCompress".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer538,
                trace_event_unique_category_group_enabled538,
                c"V8.SnapshotCompress".as_ptr(),
                h,
            );
        }
        // Have these separate from snapshot_in for compression, since we need to
        // access the compressed data as well as the uncompressed reservations.
        let startup_snapshot = startup_snapshot_in;
        let read_only_snapshot = read_only_snapshot_in;
        let shared_heap_snapshot = shared_heap_snapshot_in;
        let context_snapshots = context_snapshots_in;
        let num_contexts = vector_SnapshotData_ptr::size(context_snapshots) as u32;
        let read_only_offset = Self::ReadOnlySnapshotOffset(num_contexts as i32);
        let mut total_length = read_only_offset as usize;
        total_length = total_length.wrapping_add(SnapshotData::RawData(read_only_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::RawData(startup_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::RawData(shared_heap_snapshot).length() as usize);
        for context_snapshot in rt::values(
            vector_SnapshotData_ptr::begin_const(context_snapshots).__i_,
            vector_SnapshotData_ptr::end_const(context_snapshots).__i_,
        ) {
            total_length = total_length.wrapping_add(SnapshotData::RawData(context_snapshot).length() as usize);
        }
        let total_length_int = checked_cast_i32_CheckOnFailure_usize(total_length);
        let data = rt::operator_new(rt::array_size::<i8>(total_length_int as usize, 0)) as *mut i8;
        // Zero out pre-payload data. Part of that is only used for padding.
        rt::memset(data as *mut rt::c_void, 0i32, read_only_offset as usize);
        Self::SetHeaderValue(data, Self::kNumberOfContextsOffset, num_contexts);
        Self::SetHeaderValue(data, Self::kRehashabilityOffset, if can_be_rehashed { 1i32 } else { 0i32 } as u32);
        // Write version string into snapshot data.
        rt::memset_inline(
            data.offset(Self::kVersionStringOffset as isize) as *mut rt::c_void,
            0i32,
            Self::kVersionStringLength as usize,
        );
        Version::GetString(base_Vector_02473::<i8>::new_T_usize(
            data.offset(Self::kVersionStringOffset as isize),
            Self::kVersionStringLength as usize,
        ));
        let mut payload_offset = read_only_offset;
        // Read-only snapshot first, so it's close to the start of the blob.
        // When the blob is page-aligned in the executable, this allows the
        // RO space image within it to also be page-aligned.
        let mut payload_length = SnapshotData::RawData(read_only_snapshot).length() as u32;
        CopyBytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::RawData(read_only_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        Self::SetHeaderValue(
            data,
            Self::kReadOnlySnapshotChecksumOffset,
            Checksum(base_VectorOf_T_usize_249_128b5::<u8>(
                data.offset(payload_offset as isize) as *const u8,
                payload_length as usize,
            )),
        );
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            PrintF(c"Snapshot blob consists of:\n".as_ptr(), rt::va!());
            PrintF(c"%10d bytes for read-only\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Startup snapshot (isolate-specific data).
        Self::SetHeaderValue(data, Self::kStartupOffsetOffset, payload_offset);
        payload_length = SnapshotData::RawData(startup_snapshot).length() as u32;
        CopyBytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::RawData(startup_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            PrintF(c"%10d bytes for startup\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Shared heap.
        Self::SetHeaderValue(data, Self::kSharedHeapOffsetOffset, payload_offset);
        payload_length = SnapshotData::RawData(shared_heap_snapshot).length() as u32;
        CopyBytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::RawData(shared_heap_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            PrintF(c"%10d bytes for shared heap\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Context snapshots (context-specific data).
        for i in 0..num_contexts {
            Self::SetHeaderValue(data, Self::ContextSnapshotOffsetOffset(i as i32), payload_offset);
            let context_snapshot = *vector_SnapshotData_ptr::op_index_const(context_snapshots, i as usize);
            payload_length = SnapshotData::RawData(context_snapshot).length() as u32;
            CopyBytes::<i8>(
                data.offset(payload_offset as isize),
                SnapshotData::RawData(context_snapshot).begin() as *const i8,
                payload_length as usize,
            );
            if (*v8_flags.p()).serialization_statistics.to_bool() {
                // These prints must match the regexp in test/memory/Memory.json
                PrintF(c"%10d bytes for context #%d\n".as_ptr(), rt::va!(payload_length, i));
            }
            payload_offset = payload_offset.wrapping_add(payload_length);
        }
        if (*v8_flags.p()).serialization_statistics.to_bool() {
            PrintF(c"\n".as_ptr(), rt::va!());
        }
        let result = StartupData { data: data, raw_size: total_length_int };
        Self::SetHeaderValue(data, Self::kChecksumOffset, Checksum(Self::ChecksummedContent(&raw const result)));
        result
    }
}

pub static SnapshotImpl_CreateSnapshotBlob_trace_event_unique_atomic538: rt::Global<isize> = rt::Global::new(0);

impl SnapshotImpl {
    pub unsafe fn ExtractNumContexts(data: *const StartupData) -> u32 {
        Self::GetHeaderValue(data, Self::kNumberOfContextsOffset)
    }
}

impl Snapshot {
    pub unsafe fn GetExpectedChecksum(data: *const StartupData) -> u32 {
        SnapshotImpl::GetHeaderValue(data, SnapshotImpl::kChecksumOffset)
    }

    pub unsafe fn CalculateChecksum(data: *const StartupData) -> u32 {
        Checksum(SnapshotImpl::ChecksummedContent(data))
    }

    pub unsafe fn VerifyChecksum(data: *const StartupData) -> bool {
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let expected = Self::GetExpectedChecksum(data);
        let result = Self::CalculateChecksum(data);
        if (*v8_flags.p()).profile_deserialization.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            PrintF(c"[Verifying snapshot checksum took %0.3f ms]\n".as_ptr(), rt::va!(ms));
        }
        result == expected
    }
}

impl SnapshotImpl {
    pub unsafe fn ExtractContextOffset(data: *const StartupData, index: u32) -> u32 {
        // Extract the offset of the context at a given index from the StartupData,
        // and check that it is within bounds.
        let context_offset = Self::GetHeaderValue(data, Self::ContextSnapshotOffsetOffset(index as i32));
        let _cmp = CmpLTImpl_u32_u32(context_offset, (*data).raw_size as u32);
        rt::check!(_cmp, V8_Fatal, c"context_offset < static_cast<uint32_t>(data->raw_size)");
        context_offset
    }
}

impl Snapshot {
    pub unsafe fn ExtractRehashability(data: *const StartupData) -> bool {
        let rehashability = SnapshotImpl::GetHeaderValue(data, SnapshotImpl::kRehashabilityOffset);
        rt::check!(
            rehashability == 0 || rehashability == 1,
            V8_Fatal,
            c"rehashability != 0 implies rehashability == 1"
        );
        rehashability != 0
    }

    pub unsafe fn ExtractReadOnlySnapshotChecksum(data: *const StartupData) -> u32 {
        SnapshotImpl::GetHeaderValue(data, SnapshotImpl::kReadOnlySnapshotChecksumOffset)
    }
}

pub unsafe fn ExtractData(snapshot: *const StartupData, start_offset: u32, end_offset: u32) -> base_Vector_d161b<u8> {
    let _cmp = CmpLTImpl_u32_u32(start_offset, end_offset);
    rt::check!(_cmp, V8_Fatal, c"start_offset < end_offset");
    let _cmp = CmpLTImpl_u32_i32(end_offset, (*snapshot).raw_size);
    rt::check!(_cmp, V8_Fatal, c"end_offset < snapshot->raw_size");
    let length = end_offset.wrapping_sub(start_offset);
    let data = (*snapshot).data.offset(start_offset as isize) as *const u8;
    base_Vector_d161b::<u8>::new_T_usize(data, length as usize)
}

impl SnapshotImpl {
    pub unsafe fn ExtractStartupData(data: *const StartupData) -> base_Vector_d161b<u8> {
        ExtractData(
            data,
            Self::GetHeaderValue(data, Self::kStartupOffsetOffset),
            Self::GetHeaderValue(data, Self::kSharedHeapOffsetOffset),
        )
    }

    pub unsafe fn ExtractReadOnlyData(data: *const StartupData) -> base_Vector_d161b<u8> {
        let num_contexts = Self::ExtractNumContexts(data);
        ExtractData(
            data,
            Self::ReadOnlySnapshotOffset(num_contexts as i32),
            Self::GetHeaderValue(data, Self::kStartupOffsetOffset),
        )
    }

    pub unsafe fn ExtractSharedHeapData(data: *const StartupData) -> base_Vector_d161b<u8> {
        ExtractData(
            data,
            Self::GetHeaderValue(data, Self::kSharedHeapOffsetOffset),
            Self::GetHeaderValue(data, Self::ContextSnapshotOffsetOffset(0)),
        )
    }

    pub unsafe fn ExtractContextData(data: *const StartupData, index: u32) -> base_Vector_d161b<u8> {
        let num_contexts = Self::ExtractNumContexts(data);
        let _cmp = CmpLTImpl_u32_u32(index, num_contexts);
        rt::check!(_cmp, V8_Fatal, c"index < num_contexts");
        let context_offset = Self::ExtractContextOffset(data, index);
        let next_context_offset: u32;
        if index == num_contexts.wrapping_sub(1) {
            next_context_offset = (*data).raw_size as u32;
        } else {
            next_context_offset = Self::ExtractContextOffset(data, index.wrapping_add(1));
            let _cmp = CmpLTImpl_u32_i32(next_context_offset, (*data).raw_size);
            rt::check!(_cmp, V8_Fatal, c"next_context_offset < data->raw_size");
        }
        let context_data = (*data).data.offset(context_offset as isize) as *const u8;
        let context_length = next_context_offset.wrapping_sub(context_offset);
        base_Vector_d161b::<u8>::new_T_usize(context_data, context_length as usize)
    }

    pub unsafe fn CheckVersion(data: *const StartupData) {
        if !Snapshot::VersionIsValid(data) {
            rt::local!(version, [i8; Self::kVersionStringLength as usize]);
            rt::memset_inline(version as *mut rt::c_void, 0i32, Self::kVersionStringLength as usize);
            let _cmp =
                CmpLTImpl_u32_u32(Self::kVersionStringOffset + Self::kVersionStringLength, (*data).raw_size as u32);
            rt::check!(
                _cmp,
                V8_Fatal,
                c"kVersionStringOffset + kVersionStringLength < static_cast<uint32_t>(data->raw_size)"
            );
            Version::GetString(base_Vector_02473::<i8>::new_T_usize(
                version as *mut i8,
                Self::kVersionStringLength as usize,
            ));
            V8_Fatal(c"Version mismatch between V8 binary and snapshot.\n#   V8 binary version: %.*s\n#    Snapshot version: %.*s\n# The snapshot consists of %d bytes and contains %d context(s).".as_ptr(), rt::va!(Self::kVersionStringLength, version as *mut i8, Self::kVersionStringLength, (*data).data.offset(Self::kVersionStringOffset as isize), (*data).raw_size, Self::ExtractNumContexts(data)));
        }
    }
}

pub unsafe fn RunExtraCode(
    isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<crate::include::v8_context::Context>,
    utf8_source: *const i8,
    name: *const i8,
) -> bool {
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    let mut source_string = Local::<String_>::new();
    if !MaybeLocal::<String_>::v8_ToLocal_T_const_756_2b9e9(
        &String_::NewFromUtf8(isolate, utf8_source, new_string_type::kNormal, -1),
        &raw mut source_string,
    ) {
        return false;
    }
    let resource_name =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, name, new_string_type::kNormal, -1));
    rt::local!(origin, ScriptOrigin);
    ScriptOrigin::ctor(
        origin,
        Local::<Value>::new_T_373::<String_>(resource_name),
        0,
        0,
        false,
        -1,
        Local::<Value>::new(),
        false,
        false,
        false,
        Local::<Data>::new(),
    );
    let mut source = ScriptCompiler_Source::new_Local_String__ScriptOrigin_ref_CachedData_ptr_C(
        source_string,
        origin,
        std::ptr::null_mut::<ScriptCompiler_CachedData>(),
        std::ptr::null_mut::<ScriptCompiler_ConsumeCodeCacheTask>(),
    );
    let _source = rt::guard(&raw mut source);
    let mut script = Local::<crate::include::v8_script::Script>::new();
    if !MaybeLocal::<crate::include::v8_script::Script>::v8_ToLocal_T_const_756_2b9e9(
        &ScriptCompiler::Compile(
            context,
            &raw mut source,
            ScriptCompiler::kNoCompileOptions,
            ScriptCompiler::kNoCacheNoReason,
        ),
        &raw mut script,
    ) {
        return false;
    }
    if crate::include::v8_script::Script::Run(
        Local::<crate::include::v8_script::Script>::op_arrow(&raw const script),
        context,
    )
    .IsEmpty()
    {
        return false;
    }
    rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
    true
}

pub unsafe fn CreateSnapshotDataBlobInternal_SnapshotCreator_ref(
    function_code_handling: SnapshotCreator_FunctionCodeHandling,
    embedded_source: *const i8,
    snapshot_creator: *mut SnapshotCreator,
    serializer_flags: Flags<u32, u32>,
) -> StartupData {
    let creator = SnapshotCreatorImpl::FromSnapshotCreator(snapshot_creator);
    {
        let v8_isolate = SnapshotCreatorImpl::isolate(creator) as *mut crate::include::v8_isolate::Isolate;
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(v8_isolate));
        let context = crate::include::v8_context::Context::New(
            v8_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if !embedded_source.is_null() && !RunExtraCode(v8_isolate, context, embedded_source, c"<embedded>".as_ptr()) {
            return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
        }
        SnapshotCreatorImpl::SetDefaultContext(
            creator,
            Utils::OpenDirectHandle_Context_ptr(
                Local::<crate::include::v8_context::Context>::op_deref(&raw const context),
                false,
            ),
            SerializeEmbedderFieldsCallback::new(
                SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
    }
    SnapshotCreatorImpl::CreateBlob(creator, function_code_handling, serializer_flags)
}

pub unsafe fn CreateSnapshotDataBlobInternal(
    function_code_handling: SnapshotCreator_FunctionCodeHandling,
    embedded_source: *const i8,
    serializer_flags: Flags<u32, u32>,
) -> StartupData {
    let mut array_buffer_allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    let _array_buffer_allocator = rt::guard(&raw mut array_buffer_allocator);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = array_buffer_allocator.get();
    rt::local!(creator, SnapshotCreator);
    SnapshotCreator::ctor(creator, create_params);
    let _creator = rt::guard(creator);
    CreateSnapshotDataBlobInternal_SnapshotCreator_ref(
        function_code_handling,
        embedded_source,
        creator,
        serializer_flags,
    )
}

pub unsafe fn CreateSnapshotDataBlobInternalForInspectorTest(
    function_code_handling: SnapshotCreator_FunctionCodeHandling,
    embedded_source: *const i8,
) -> StartupData {
    CreateSnapshotDataBlobInternal(function_code_handling, embedded_source, Snapshot::kDefaultSerializerFlags)
}

pub unsafe fn WarmUpSnapshotDataBlobInternal(cold_snapshot_blob: StartupData, warmup_source: *const i8) -> StartupData {
    rt::check!(
        cold_snapshot_blob.raw_size > 0 && !cold_snapshot_blob.data.is_null(),
        V8_Fatal,
        c"cold_snapshot_blob.raw_size > 0 && cold_snapshot_blob.data != nullptr"
    );
    rt::check!(!warmup_source.is_null(), V8_Fatal, c"(warmup_source) != nullptr");
    // Use following steps to create a warmed up snapshot blob from a cold one:
    //  - Create a new isolate from the cold snapshot.
    //  - Create a new context to run the warmup script. This will trigger
    //    compilation of executed functions.
    //  - Create a new context. This context will be unpolluted.
    //  - Serialize the isolate and the second context into a new snapshot blob.

    let mut allocator = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
    let _allocator = rt::guard(&raw mut allocator);
    rt::local!(params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(params);
    let _params = rt::guard(params);
    (*params).snapshot_blob = &raw const cold_snapshot_blob;
    (*params).array_buffer_allocator = allocator.get();
    rt::local!(snapshot_creator, SnapshotCreator);
    SnapshotCreator::ctor(snapshot_creator, params);
    let _snapshot_creator = rt::guard(snapshot_creator);
    let isolate = SnapshotCreator::GetIsolate(snapshot_creator);
    {
        let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        let context = crate::include::v8_context::Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if !RunExtraCode(isolate, context, warmup_source, c"<warm-up>".as_ptr()) {
            return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
        }
    }
    {
        let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
        crate::include::v8_isolate::Isolate::ContextDisposedNotification_ContextDependants(
            isolate,
            context_dependants::kNoDependants,
        );
        let context = crate::include::v8_context::Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        SnapshotCreator::SetDefaultContext(
            snapshot_creator,
            context,
            SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
    }
    SnapshotCreator::CreateBlob(snapshot_creator, snapshot_creator_function_code_handling::kKeep)
}

impl SnapshotCreatorImpl {
    pub unsafe fn InitInternal(this: *mut Self, blob: *const StartupData) {
        Isolate::enable_serializer((*this).isolate_);
        Isolate::Enter((*this).isolate_);
        if !blob.is_null() && (*blob).raw_size > 0 {
            Isolate::set_snapshot_blob((*this).isolate_, blob);
            Snapshot::Initialize((*this).isolate_);
        } else {
            Isolate::InitWithoutSnapshot((*this).isolate_);
        }
        BaselineBatchCompiler::set_enabled(Isolate::baseline_batch_compiler((*this).isolate_), false);
        // Reserve a spot for the default context s.t. the call sequence of
        // SetDefaultContext / AddContext remains independent.
        vector_SerializableContext::__Cr_push_back_T_6da8b(
            &raw mut (*this).contexts_,
            &mut SnapshotCreatorImpl_SerializableContext::new(),
        );
    }

    /// This ctor is used for internal usages:
    /// 1. %ProfileCreateSnapshotDataBlob(): Needs to hook into an existing
    ///    Isolate.
    ///
    /// TODO(v8:14490): Refactor 1. to go through the public API and simplify this
    /// part of the internal snapshot creator.
    pub unsafe fn ctor_Isolate_ptr_isize_ptr_StartupData_ptr_bool(
        this: *mut Self,
        isolate: *mut Isolate,
        api_external_references: *const isize,
        existing_blob: *const StartupData,
        owns_isolate: bool,
    ) {
        (*this).owns_isolate_ = owns_isolate;
        (*this).isolate_ = if isolate.is_null() { Isolate::New() } else { isolate };
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_165(ArrayBuffer_Allocator::NewDefaultAllocator());
        (*this).contexts_ = vector_SerializableContext::new();
        Isolate::set_array_buffer_allocator((*this).isolate_, (*this).array_buffer_allocator_.get());
        Isolate::set_api_external_references((*this).isolate_, api_external_references);
        Self::InitInternal(
            this,
            if !existing_blob.is_null() { existing_blob } else { Snapshot::DefaultSnapshotBlob() },
        );
    }

    pub unsafe fn ctor(this: *mut Self, params: *const Isolate_CreateParams) {
        Self::ctor_Isolate_ptr_bool_CreateParams_ref(this, Isolate::New(), true, params);
    }

    pub unsafe fn ctor_Isolate_ptr_CreateParams_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        params: *const Isolate_CreateParams,
    ) {
        Self::ctor_Isolate_ptr_bool_CreateParams_ref(this, isolate, false, params);
    }

    pub unsafe fn ctor_Isolate_ptr_bool_CreateParams_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        owns_isolate: bool,
        params: *const Isolate_CreateParams,
    ) {
        (*this).owns_isolate_ = owns_isolate;
        (*this).isolate_ = isolate;
        (*this).array_buffer_allocator_ = unique_ptr_Allocator::new_157();
        (*this).contexts_ = vector_SerializableContext::new();
        {
            let mut allocator = shared_ptr::<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>::__Cr_new_T_d58d3(
                (*params).array_buffer_allocator_shared,
            );
            let _allocator = rt::guard(&raw mut allocator);
            if allocator.__Cr_to_bool_const_8afed() {
                rt::check!(
                    (*params).array_buffer_allocator.is_null() || (*params).array_buffer_allocator == allocator.get(),
                    V8_Fatal,
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                Isolate::set_array_buffer_allocator((*this).isolate_, allocator.get());
                Isolate::set_array_buffer_allocator_shared(
                    (*this).isolate_,
                    shared_ptr::<ArrayBuffer_Allocator, *mut ArrayBuffer_Allocator>::__Cr_new_T_8c1f9(
                        &raw mut allocator,
                    ),
                );
            } else {
                rt::check!(
                    !(*params).array_buffer_allocator.is_null(),
                    V8_Fatal,
                    c"(params.array_buffer_allocator) != nullptr"
                );
                Isolate::set_array_buffer_allocator((*this).isolate_, (*params).array_buffer_allocator);
            }
        }
        Isolate::set_api_external_references((*this).isolate_, (*params).external_references);
        let mut cpp_heap = (*params).cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = __Cr_unique_ptr_CppHeap_ec652::release(
                &mut rt::scoped(CppHeap::Create(
                    V8::GetCurrentPlatform(),
                    &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0))
                        .0,
                ))
                .0,
            );
        }
        Heap::ConfigureHeap(Isolate::heap((*this).isolate_), &raw const (*params).constraints, cpp_heap);
        Self::InitInternal(
            this,
            if !(*params).snapshot_blob.is_null() { (*params).snapshot_blob } else { Snapshot::DefaultSnapshotBlob() },
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        if ReadOnlySpace::writable(Heap::read_only_space(Isolate::heap((*this).isolate_))) {
            // Finalize the RO heap in order to leave the Isolate in a consistent state.
            ReadOnlyHeap::OnCreateHeapObjectsComplete(Isolate::read_only_heap((*this).isolate_), (*this).isolate_);
        }
        // Destroy leftover global handles (i.e. if CreateBlob was never called).
        let mut i: usize = 0;
        while i < vector_SerializableContext::size(&raw const (*this).contexts_) {
            GlobalHandles::Destroy(
                (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, i)).handle_location,
            );
            (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, i)).handle_location =
                std::ptr::null_mut::<usize>();
            i = i.wrapping_add(1);
        }
        Isolate::Exit((*this).isolate_);
        if (*this).owns_isolate_ {
            Isolate::Delete((*this).isolate_);
        }
        vector_SerializableContext::__Cr_dtor_6810b(&raw mut (*this).contexts_);
        unique_ptr_Allocator::__Cr_dtor_9c596(&raw mut (*this).array_buffer_allocator_);
    }

    pub unsafe fn SetDefaultContext(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        rt::check!(
            Heap::Contains(Isolate::heap((*this).isolate_), context.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"isolate_->heap()->Contains(*context)"
        );
        (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, Self::kDefaultContextIndex))
            .handle_location = GlobalHandles::internal_Create_T_19_50ebd::<NativeContext>(
            Isolate::global_handles((*this).isolate_),
            context.internal_op_deref_const_6bcd5(),
        )
        .base
        .location();
        (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, Self::kDefaultContextIndex)).callback =
            callback;
    }

    pub unsafe fn AddContext(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        mut callback: SerializeEmbedderFieldsCallback,
    ) -> usize {
        rt::check!(
            Heap::Contains(Isolate::heap((*this).isolate_), context.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"isolate_->heap()->Contains(*context)"
        );
        let index =
            vector_SerializableContext::size(&raw const (*this).contexts_).wrapping_sub(Self::kFirstAddtlContextIndex);
        vector_SerializableContext::emplace_back_usize_ptr_bc11(
            &raw mut (*this).contexts_,
            GlobalHandles::internal_Create_T_19_50ebd::<NativeContext>(
                Isolate::global_handles((*this).isolate_),
                context.internal_op_deref_const_6bcd5(),
            )
            .base
            .location(),
            &raw mut callback,
        );
        index
    }

    pub unsafe fn AddData_DirectHandle_NativeContext(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        object: usize,
    ) -> usize {
        rt::check!(
            Heap::Contains(Isolate::heap((*this).isolate_), context.internal_op_deref_const_6bcd5().base),
            V8_Fatal,
            c"isolate_->heap()->Contains(*context)"
        );
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let obj =
            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Tagged_Object::new_usize(object), (*this).isolate_);
        let mut list: DirectHandle<ArrayList> = if !IsArrayList(Context::serialized_objects(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context,
        )) {
            ArrayList::New_Isolate((*this).isolate_, 1, allocation_type::kYoung)
        } else {
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ArrayList>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayList>(
                    Context::serialized_objects(
                        context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            )
        };
        let index = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) as usize;
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            (*this).isolate_,
            list,
            obj,
            allocation_type::kYoung,
        );
        Context::set_serialized_objects(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            list.internal_op_deref_const_6bcd5().base,
        );
        index
    }

    pub unsafe fn AddData(this: *mut Self, object: usize) -> usize {
        let _scope = rt::scoped(HandleScope::new((*this).isolate_));
        let obj =
            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(Tagged_Object::new_usize(object), (*this).isolate_);
        let mut list: DirectHandle<ArrayList> =
            if !IsArrayList(Heap::serialized_objects(Isolate::heap((*this).isolate_))) {
                ArrayList::New_Isolate((*this).isolate_, 1, allocation_type::kYoung)
            } else {
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<ArrayList>(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayList>(
                        Heap::serialized_objects(Isolate::heap((*this).isolate_)),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                )
            };
        let index = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        )) as usize;
        list = ArrayList::internal_Add_Isolate_ptr_DirectHandle_ArrayList_DirectHandle_ae33a(
            (*this).isolate_,
            list,
            obj,
            allocation_type::kYoung,
        );
        Heap::SetSerializedObjects(Isolate::heap((*this).isolate_), list.internal_op_deref_const_6bcd5().base);
        index
    }

    pub unsafe fn context_at(this: *const Self, i: usize) -> DirectHandle<NativeContext> {
        DirectHandle::<NativeContext>::FromSlot(
            (*vector_SerializableContext::op_index_const(&raw const (*this).contexts_, i)).handle_location,
        )
    }
}

pub unsafe fn ConvertSerializedObjectsToFixedArray(isolate: *mut Isolate) {
    if !IsArrayList(Heap::serialized_objects(Isolate::heap(isolate))) {
        Heap::SetSerializedObjects(
            Isolate::heap(isolate),
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base,
        );
    } else {
        let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayList>(
                Heap::serialized_objects(Isolate::heap(isolate)),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let elements = ArrayList::ToFixedArray(isolate, list, allocation_type::kYoung);
        Heap::SetSerializedObjects(Isolate::heap(isolate), elements.internal_op_deref_const_6bcd5().base);
    }
}

pub unsafe fn ConvertSerializedObjectsToFixedArray_DirectHandle_NativeContext(
    isolate: *mut Isolate,
    context: DirectHandle<NativeContext>,
) {
    if !IsArrayList(Context::serialized_objects(
        context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
    )) {
        Context::set_serialized_objects(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            ReadOnlyRoots::new_Isolate_ptr(isolate).empty_fixed_array().base.base,
        );
    } else {
        let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayList>(
                Context::serialized_objects(
                    context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Context
                ),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        let elements = ArrayList::ToFixedArray(isolate, list, allocation_type::kYoung);
        Context::set_serialized_objects(
            context.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Context,
            elements.internal_op_deref_const_6bcd5().base,
        );
    }
}

impl SnapshotCreatorImpl {
    pub unsafe fn CreateBlob(
        this: *mut Self,
        function_code_handling: SnapshotCreator_FunctionCodeHandling,
        serializer_flags: Flags<u32, u32>,
    ) -> StartupData {
        rt::check!(!Self::created(this), V8_Fatal, c"!created()");
        rt::check!(
            !(*vector_SerializableContext::op_index(&raw mut (*this).contexts_, Self::kDefaultContextIndex))
                .handle_location
                .is_null(),
            V8_Fatal,
            c"contexts_[kDefaultContextIndex].handle_location != nullptr"
        );
        let num_contexts = vector_SerializableContext::size(&raw const (*this).contexts_);
        let num_additional_contexts = num_contexts.wrapping_sub(1);
        // Create and store lists of embedder-provided data needed during
        // serialization.
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            // Convert list of context-independent data to FixedArray.
            ConvertSerializedObjectsToFixedArray((*this).isolate_);
            // Convert lists of context-dependent data to FixedArray.
            for i in 0..num_contexts {
                ConvertSerializedObjectsToFixedArray_DirectHandle_NativeContext(
                    (*this).isolate_,
                    Self::context_at(this, i),
                );
            }
            // We need to store the global proxy size upfront in case we need the
            // bootstrapper to create a global proxy before we deserialize the context.
            let global_proxy_sizes = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
                    num_additional_contexts as u32,
                    allocation_type::kOld,
                    AllocationHint::new(),
                ),
            );
            for i in Self::kFirstAddtlContextIndex..num_contexts {
                TaggedArrayBase_FixedArray_Object::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    global_proxy_sizes.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase_FixedArray_Object,
                    i.wrapping_sub(Self::kFirstAddtlContextIndex) as u32,
                    Smi::FromInt(HeapObject::Size(
                        NativeContext::global_proxy(
                            Self::context_at(this, i).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        )
                        .op_arrow() as *const HeapObject,
                    )),
                );
            }
            Heap::SetSerializedGlobalProxySizes(
                Isolate::heap((*this).isolate_),
                global_proxy_sizes.internal_op_deref_const_6bcd5(),
            );
        }
        // We might rehash strings and re-sort descriptors. Clear the lookup cache.
        DescriptorLookupCache::Clear(Isolate::descriptor_lookup_cache((*this).isolate_));
        // If we don't do this then we end up with a stray root pointing at the
        // context even after we have disposed of the context.
        {
            // Note that we need to run a garbage collection without stack at this
            // point, so that all dead objects are reclaimed. This is required to avoid
            // conservative stack scanning and guarantee deterministic behaviour.
            rt::local!(stack_scope, EmbedderStackStateScope);
            EmbedderStackStateScope::ctor(
                stack_scope,
                Isolate::heap((*this).isolate_),
                embedder_stack_state_origin::kExplicitInvocation,
                embedder_stack_state::kNoHeapPointers,
            );
            let _stack_scope = rt::guard(stack_scope);
            Heap::CollectAllAvailableGarbage(
                Isolate::heap((*this).isolate_),
                garbage_collection_reason::kSnapshotCreator,
            );
        }
        {
            let _scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
            Heap::CompactWeakArrayLists(Isolate::heap((*this).isolate_));
        }
        Snapshot::ClearReconstructableDataForSerialization(
            (*this).isolate_,
            function_code_handling == snapshot_creator_function_code_handling::kClear,
        );
        let safepoint_kind: SafepointKind = if Isolate::has_shared_space((*this).isolate_) {
            safepoint_kind::kGlobal
        } else {
            safepoint_kind::kIsolate
        };
        rt::local!(safepoint_scope, SafepointScope);
        SafepointScope::ctor(safepoint_scope, (*this).isolate_, safepoint_kind);
        let _safepoint_scope = rt::guard(safepoint_scope);
        let no_gc_from_here_on = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        // RO space is usually writable when serializing a snapshot s.t. preceding
        // heap initialization can also extend RO space. There are notable exceptions
        // though, including --stress-snapshot and serializer cctests.
        if ReadOnlySpace::writable(Heap::read_only_space(Isolate::heap((*this).isolate_))) {
            // Promote objects from mutable heap spaces to read-only space prior to
            // serialization. Objects can be promoted if a) they are themselves
            // immutable-after-deserialization and b) all objects in the transitive
            // object graph also satisfy condition a).
            ReadOnlyPromotion::Promote((*this).isolate_, safepoint_scope, &raw const no_gc_from_here_on);
            // When creating the snapshot from scratch, we are responsible for sealing
            // the RO heap here. Note we cannot delegate the responsibility e.g. to
            // Isolate::Init since it should still be possible to allocate into RO
            // space after the Isolate has been initialized, for example as part of
            // Context creation.
            ReadOnlyHeap::OnCreateHeapObjectsComplete(Isolate::read_only_heap((*this).isolate_), (*this).isolate_);
        }
        // Create a vector with all contexts and destroy associated global handles.
        // This is important because serialization visits active global handles as
        // roots, which we don't want for our internal SnapshotCreatorImpl-related
        // data.
        // Note these contexts may be dead after calling Clear(), but will not be
        // collected until serialization completes and the DisallowGarbageCollection
        // scope above goes out of scope.
        let mut raw_contexts = vector_Tagged_Context::new();
        let _raw_contexts = rt::guard(&raw mut raw_contexts);
        vector_Tagged_Context::__Cr_reserve_usize_4df19(&raw mut raw_contexts, num_contexts);
        {
            let _scope_3 = rt::scoped(HandleScope::new((*this).isolate_));
            for i in 0..num_contexts {
                vector_Tagged_Context::__Cr_push_back_T_780bf(
                    &raw mut raw_contexts,
                    internal_Tagged_c3d49::<Context, Tagged_HeapObject>::internal_new_T_768_2b277::<NativeContext>(
                        Self::context_at(this, i).internal_op_deref_const_6bcd5(),
                    ),
                );
                GlobalHandles::Destroy(
                    (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, i)).handle_location,
                );
                (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, i)).handle_location =
                    std::ptr::null_mut::<usize>();
            }
        }
        // Check that values referenced by global/eternal handles are accounted for.
        rt::local!(handle_checker, SerializedHandleChecker);
        SerializedHandleChecker::ctor(handle_checker, (*this).isolate_, &raw mut raw_contexts);
        let _handle_checker = rt::guard(handle_checker);
        if !SerializedHandleChecker::CheckGlobalAndEternalHandles(handle_checker) {
            rt::fatal!(V8_Fatal, c"CheckGlobalAndEternalHandles failed");
        }
        // Create a vector with all embedder fields serializers.
        let mut raw_callbacks = vector_SerializeEmbedderFieldsCallback::new();
        let _raw_callbacks = rt::guard(&raw mut raw_callbacks);
        vector_SerializeEmbedderFieldsCallback::__Cr_reserve_usize_4df19(&raw mut raw_callbacks, num_contexts);
        for i in 0..num_contexts {
            vector_SerializeEmbedderFieldsCallback::__Cr_push_back_T_e0fab(
                &raw mut raw_callbacks,
                &raw const (*vector_SerializableContext::op_index(&raw mut (*this).contexts_, i)).callback,
            );
        }
        vector_SerializableContext::__Cr_clear_b473f(&raw mut (*this).contexts_);
        Snapshot::Create(
            (*this).isolate_,
            &raw mut raw_contexts,
            &raw const raw_callbacks,
            safepoint_scope,
            &raw const no_gc_from_here_on,
            serializer_flags,
        )
    }

    pub unsafe fn FromSnapshotCreator(snapshot_creator: *mut SnapshotCreator) -> *mut Self { (*snapshot_creator).impl_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Snapshot {
    pub _empty: u8,
}

// ---------------- Serialization -------------------------------------------

pub type Snapshot_SerializerFlag = u32;
impl Snapshot {
    /// If set, serializes unknown external references as verbatim data. This
    /// usually leads to invalid state if the snapshot is deserialized in a
    /// different isolate or a different process.
    /// If unset, all external references must be known to the encoder.
    pub const kAllowUnknownExternalReferencesForTesting: Snapshot_SerializerFlag = 1 << 0;
    /// If set, the serializer enters a more permissive mode which allows
    /// serialization of a currently active, running isolate. This has multiple
    /// effects; for example, open handles are allowed, microtasks may exist,
    /// etc. Note that in this mode, the serializer is allowed to skip
    /// visitation of certain problematic areas even if they are non-empty. The
    /// resulting snapshot is not guaranteed to result in a runnable context
    /// after deserialization.
    /// If unset, we assert that these previously mentioned areas are empty.
    pub const kAllowActiveIsolateForTesting: Snapshot_SerializerFlag = 1 << 1;
    /// If set, the ReadOnlySerializer and the SharedHeapSerializer reconstructs
    /// their respective object caches from the existing ReadOnlyHeap's read-only
    /// object cache or the existing shared heap's object cache so the same
    /// mapping is used.  This mode is used for testing deserialization of a
    /// snapshot from a live isolate that's using a shared ReadOnlyHeap or is
    /// attached to a shared isolate. Otherwise during deserialization the
    /// indices will mismatch, causing deserialization crashes when e.g. types
    /// mismatch.  If unset, the read-only object cache is populated as read-only
    /// objects are serialized, and the shared heap object cache is populated as
    /// shared heap objects are serialized.
    pub const kReconstructReadOnlyAndSharedObjectCachesForTesting: Snapshot_SerializerFlag = 1 << 2;
    /// If set, allows serializing trusted objects whose maps are not in
    /// SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOT_LIST. This is enabled for snapshot
    /// serialization, while code serialization disallows non-serializable
    /// trusted objects by default.
    pub const kAllowSerializingAllTrustedObjects: Snapshot_SerializerFlag = 1 << 3;

    pub const kDefaultSerializerFlags: Flags<u32, u32> = Flags::<u32, u32> { mask_: 0, _of: std::marker::PhantomData };

    /// To be implemented by the snapshot source.
    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn DefaultSnapshotBlob() -> *const StartupData {
        rt::gap("never defined: v8::internal::Snapshot::DefaultSnapshotBlob, src/snapshot/snapshot.h:119")
    }

    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn ShouldVerifyChecksum(p0: *const StartupData) -> bool {
        rt::gap("never defined: v8::internal::Snapshot::ShouldVerifyChecksum, src/snapshot/snapshot.h:120")
    }
}

#[cfg(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
))]
pub unsafe fn SetSnapshotFromFile(p0: *mut StartupData) {
    rt::gap("never defined: v8::internal::SetSnapshotFromFile, src/snapshot/snapshot.h:153")
}

/// The implementation of the API-exposed class SnapshotCreator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotCreatorImpl {
    pub owns_isolate_: bool,
    pub isolate_: *mut Isolate,
    pub array_buffer_allocator_: unique_ptr_Allocator,
    pub contexts_: vector_SerializableContext,
}

impl SnapshotCreatorImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    pub const kDefaultContextIndex: usize = 0;

    pub const kFirstAddtlContextIndex: usize = Self::kDefaultContextIndex + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotCreatorImpl_SerializableContext {
    /// A GlobalHandle.
    pub handle_location: *mut usize,
    pub callback: SerializeEmbedderFieldsCallback,
}

impl SnapshotCreatorImpl_SerializableContext {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            handle_location: std::ptr::null_mut::<usize>(),
            callback: SerializeEmbedderFieldsCallback::new(
                SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        }
    }

    #[inline]
    pub unsafe fn new_usize_ptr(handle_location: *mut usize, callback: SerializeEmbedderFieldsCallback) -> Self {
        Self { handle_location, callback }
    }
}

impl SnapshotCreatorImpl {
    #[inline]
    pub unsafe fn created(this: *const Self) -> bool {
        vector_SerializableContext::size(&raw const (*this).contexts_) == 0
    }
}
