// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot.cc, src/snapshot/snapshot.h

use std::marker::PhantomData;
#[cfg(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
))]
use crate::src::snapshot::snapshot::set_snapshot_from_file as set_snapshot_from_file_;
#[cfg(feature = "mksnapshot")]
use crate::src::snapshot::snapshot_empty::set_snapshot_from_file as set_snapshot_from_file_;
#[cfg(not(any(
    feature = "mksnapshot",
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
)))]
use crate::src::snapshot::snapshot_external::set_snapshot_from_file as set_snapshot_from_file_;
use crate::builtin_definitions::builtin;
use crate::imports::strncmp;
use crate::include::{v8_context, v8_isolate, v8_local_handle, v8_script};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::ContextScope;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{ContextDependants, CreateParams};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::{NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    FunctionCodeHandling, SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
    SnapshotCreator, StartupData,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::vector::{VectorContextTagged, VectorCustomSpaceBase, VectorSharedFunctionInfoHandle, vector};
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_implies, check_lt, check_not_null, cmp_lt_impl, fatal, v8_fatal};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, GarbageCollectionReason, INT32_SIZE, POINTER_ALIGNMENT_MASK, UINT32_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::heap::{EmbedderStackStateOrigin, EmbedderStackStateScope, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::read_only_promotion::ReadOnlyPromotion;
use crate::src::heap::safepoint::{SafepointKind, SafepointScope};
use crate::src::init::v8::V8;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{ArrayList, FixedArray};
use crate::src::objects::heap_object::{
    HeapObject, is_array_list, is_js_function_heap_object, is_js_regexp_heap_object, is_native_context_heap_object,
    is_script_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::js_regexp::JSRegExp;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::context_deserializer::ContextDeserializer;
use crate::src::snapshot::context_serializer::ContextSerializer;
use crate::src::snapshot::read_only_serializer::ReadOnlySerializer;
use crate::src::snapshot::serializer_deserializer::{DeserializeEmbedderFieldsCallback, SerializeEmbedderFieldsCallback};
use crate::src::snapshot::shared_heap_serializer::SharedHeapSerializer;
use crate::src::snapshot::snapshot_data::SnapshotData;
use crate::src::snapshot::snapshot_utils::checksum;
use crate::src::snapshot::startup_serializer::{SerializedHandleChecker, StartupSerializer};
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::memcopy::copy_bytes;
use crate::src::utils::utils::printf;
use crate::src::utils::version::Version;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{include::v8_internal::NULL_ADDRESS, src::snapshot::serializer::Serializer};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Snapshot {
    pub _empty: u8,
}

// ---------------- Serialization -------------------------------------------

pub type SerializerFlag = u32;
impl Snapshot {
    /// If set, serializes unknown external references as verbatim data. This
    /// usually leads to invalid state if the snapshot is deserialized in a
    /// different isolate or a different process.
    /// If unset, all external references must be known to the encoder.
    pub const ALLOW_UNKNOWN_EXTERNAL_REFERENCES_FOR_TESTING: SerializerFlag = 1 << 0;
    /// If set, the serializer enters a more permissive mode which allows
    /// serialization of a currently active, running isolate. This has multiple
    /// effects; for example, open handles are allowed, microtasks may exist,
    /// etc. Note that in this mode, the serializer is allowed to skip
    /// visitation of certain problematic areas even if they are non-empty. The
    /// resulting snapshot is not guaranteed to result in a runnable context
    /// after deserialization.
    /// If unset, we assert that these previously mentioned areas are empty.
    pub const ALLOW_ACTIVE_ISOLATE_FOR_TESTING: SerializerFlag = 1 << 1;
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
    pub const RECONSTRUCT_READ_ONLY_AND_SHARED_OBJECT_CACHES_FOR_TESTING: SerializerFlag = 1 << 2;
    /// If set, allows serializing trusted objects whose maps are not in
    /// SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOT_LIST. This is enabled for snapshot
    /// serialization, while code serialization disallows non-serializable
    /// trusted objects by default.
    pub const ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS: SerializerFlag = 1 << 3;

    pub const DEFAULT_SERIALIZER_FLAGS: Flags<u32, u32, u32> = Flags::<u32, u32, u32> { mask: 0, _of: PhantomData };

    /// To be implemented by the snapshot source.
    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn default_snapshot_blob() -> Ptr<StartupData> {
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
    pub unsafe fn should_verify_checksum(p0: Ptr<StartupData>) -> bool {
        rt::gap("never defined: v8::internal::Snapshot::ShouldVerifyChecksum, src/snapshot/snapshot.h:120")
    }
}

pub unsafe fn set_snapshot_from_file_plain(p0: *mut StartupData) { set_snapshot_from_file_(Ptr::new(p0)) }

#[cfg(any(
    feature = "v8_heap_base_unittests",
    feature = "bigint_shell",
    feature = "dtoa_benchmark",
    feature = "empty_benchmark",
    feature = "libv8_debug_helper.so",
    feature = "metagen"
))]
pub unsafe fn set_snapshot_from_file(p0: Ptr<StartupData>) {
    rt::gap("never defined: v8::internal::SetSnapshotFromFile, src/snapshot/snapshot.h:153")
}

/// The implementation of the API-exposed class SnapshotCreator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotCreatorImpl {
    pub owns_isolate: bool,
    pub isolate: Ptr<Isolate>,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub contexts: vector<SerializableContext, allocator<SerializableContext>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableContext {
    /// A GlobalHandle.
    pub handle_location: Ptr<usize>,
    pub callback: SerializeEmbedderFieldsCallback,
}

impl SerializableContext {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            handle_location: Ptr::null(),
            callback: SerializeEmbedderFieldsCallback::new(
                SerializeInternalFieldsCallback::new(None, Ptr::null()),
                SerializeContextDataCallback::new(None, Ptr::null()),
                SerializeAPIWrapperCallback::new(None, Ptr::null()),
            ),
        }
    }

    #[inline]
    pub unsafe fn with_handle_location(handle_location: Ptr<usize>, callback: SerializeEmbedderFieldsCallback) -> Self {
        Self { handle_location, callback }
    }
}

impl SnapshotCreatorImpl {
    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    pub const DEFAULT_CONTEXT_INDEX: usize = 0;

    pub const FIRST_ADDTL_CONTEXT_INDEX: usize = Self::DEFAULT_CONTEXT_INDEX + 1;

    #[inline]
    pub unsafe fn created(&self) -> bool { self.contexts.size() == 0 }
}

// The common functionality when building with or without snapshots.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotImpl {
    pub _empty: u8,
}

impl SnapshotImpl {
    #[inline]
    // DCHECK_NOT_NULL(data);
    // DCHECK_LT(offset, static_cast<uint32_t>(data->raw_size));
    pub unsafe fn get_header_value(data: Ptr<StartupData>, offset: u32) -> u32 {
        read_little_endian_value((data.data.raw() as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set_header_value(data: Ptr<i8>, offset: u32, value: u32) {
        write_little_endian_value((data.raw() as usize).wrapping_add(offset as usize), value);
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

    pub const NUMBER_OF_CONTEXTS_OFFSET: u32 = 0;

    /// TODO(yangguo): generalize rehashing, and remove this flag.
    pub const REHASHABILITY_OFFSET: u32 = Self::NUMBER_OF_CONTEXTS_OFFSET + UINT32_SIZE as u32;

    pub const CHECKSUM_OFFSET: u32 = Self::REHASHABILITY_OFFSET + UINT32_SIZE as u32;

    pub const READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET: u32 = Self::CHECKSUM_OFFSET + UINT32_SIZE as u32;

    pub const VERSION_STRING_OFFSET: u32 = Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET + UINT32_SIZE as u32;

    pub const VERSION_STRING_LENGTH: u32 = 64;

    pub const STARTUP_OFFSET_OFFSET: u32 = Self::VERSION_STRING_OFFSET + Self::VERSION_STRING_LENGTH;

    pub const SHARED_HEAP_OFFSET_OFFSET: u32 = Self::STARTUP_OFFSET_OFFSET + UINT32_SIZE as u32;

    pub const FIRST_CONTEXT_OFFSET_OFFSET: u32 = Self::SHARED_HEAP_OFFSET_OFFSET + UINT32_SIZE as u32;

    #[inline]
    pub unsafe fn checksummed_content(data: Ptr<StartupData>) -> Vector<u8> {
        // The hashed region is everything but the header slots up-to-and-including
        // the checksum slot itself.
        // TODO(jgruber): We currently exclude #contexts and rehashability. This
        // seems arbitrary and I think we could shuffle header slot order around to
        // include them, just for consistency.
        const { assert!(Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET == Self::CHECKSUM_OFFSET + UINT32_SIZE as u32) };
        let checksum_start = Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET;
        Vector::with_data(
            data.data.offset(checksum_start as isize).cast(),
            (data.raw_size as u32).wrapping_sub(checksum_start) as usize,
        )
    }

    /// The read-only snapshot is placed first, right after the header.
    #[inline]
    pub unsafe fn read_only_snapshot_offset(num_contexts: i32) -> u32 {
        ((Self::FIRST_CONTEXT_OFFSET_OFFSET.wrapping_add(num_contexts.wrapping_mul(INT32_SIZE) as u32) as isize
            + POINTER_ALIGNMENT_MASK)
            & !POINTER_ALIGNMENT_MASK) as u32
    }

    #[inline]
    pub unsafe fn context_snapshot_offset_offset(index: i32) -> u32 {
        Self::FIRST_CONTEXT_OFFSET_OFFSET.wrapping_add(index.wrapping_mul(INT32_SIZE) as u32)
    }
}

pub unsafe fn maybe_decompress(ret: Ptr<SnapshotData>, isolate: Ptr<Isolate>, snapshot_data: Vector<u8>) {
    *ret.m() = SnapshotData::new(snapshot_data);
}

impl Snapshot {
    // ---------------- Helper methods ------------------------------------------

    pub unsafe fn has_context_snapshot(isolate: Ptr<Isolate>, index: usize) -> bool {
        // Do not use snapshots if the isolate is used to create snapshots.
        let blob = isolate.snapshot_blob();
        if blob.is_null() {
            return false;
        }
        if blob.data.is_null() {
            return false;
        }
        let num_contexts = SnapshotImpl::extract_num_contexts(blob) as usize;
        index < num_contexts
    }

    pub unsafe fn version_is_valid(data: Ptr<StartupData>) -> bool {
        rt::local!(version, [i8; SnapshotImpl::VERSION_STRING_LENGTH as usize]);
        rt::memset_inline(version.cast::<rt::c_void>(), 0i32, SnapshotImpl::VERSION_STRING_LENGTH as usize);
        check_lt!(SnapshotImpl::VERSION_STRING_OFFSET + SnapshotImpl::VERSION_STRING_LENGTH, data.raw_size as u32, c"SnapshotImpl::kVersionStringOffset + SnapshotImpl::kVersionStringLength < static_cast<uint32_t>(data->raw_size)");
        Version::get_string(Vector::with_data(version.cast(), SnapshotImpl::VERSION_STRING_LENGTH as usize));
        strncmp(
            version.raw() as *const i8,
            data.data.offset(SnapshotImpl::VERSION_STRING_OFFSET as isize).raw(),
            SnapshotImpl::VERSION_STRING_LENGTH as usize,
        ) == 0
    }

    // ---------------- Deserialization -----------------------------------------

    /// Initialize the Isolate from the internal snapshot. Returns false if no
    /// snapshot could be found.
    pub unsafe fn initialize(isolate: Ptr<Isolate>) -> bool {
        if !isolate.snapshot_available() {
            return false;
        }
        let blob = isolate.snapshot_blob();
        SnapshotImpl::check_version(blob);
        if Self::should_verify_checksum(blob) {
            check!(Self::verify_checksum(blob), c"VerifyChecksum(blob)");
        }
        let startup_data = SnapshotImpl::extract_startup_data(blob);
        let read_only_data = SnapshotImpl::extract_read_only_data(blob);
        let shared_heap_data = SnapshotImpl::extract_shared_heap_data(blob);
        rt::object!(SnapshotData, startup_snapshot_data = maybe_decompress(isolate, startup_data));
        rt::object!(SnapshotData, read_only_snapshot_data = maybe_decompress(isolate, read_only_data));
        rt::object!(SnapshotData, shared_heap_snapshot_data = maybe_decompress(isolate, shared_heap_data));
        isolate.init_with_snapshot(
            startup_snapshot_data,
            read_only_snapshot_data,
            shared_heap_snapshot_data,
            Self::extract_rehashability(blob),
        )
    }

    /// Create a new context using the internal context snapshot.
    pub unsafe fn new_context_from_snapshot(
        isolate: Ptr<Isolate>,
        global_proxy: DirectHandle<JSGlobalProxy>,
        context_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        if !isolate.snapshot_available() {
            return MaybeDirectHandle::from_direct_handle(<DirectHandle<Context>>::new());
        }
        let blob = isolate.snapshot_blob();
        let can_rehash = Self::extract_rehashability(blob);
        let context_data = SnapshotImpl::extract_context_data(blob, context_index as u32);
        rt::object!(SnapshotData, snapshot_data = maybe_decompress(isolate, context_data));
        ContextDeserializer::deserialize_context(
            isolate,
            snapshot_data,
            context_index,
            can_rehash,
            global_proxy,
            embedder_fields_deserializer,
        )
    }

    pub unsafe fn clear_reconstructable_data_for_serialization(isolate: Ptr<Isolate>, clear_recompilable_data: bool) {
        // Clear SFIs and JSRegExps.

        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(VectorSharedFunctionInfoHandle, sfis_to_clear = VectorSharedFunctionInfoHandle::new());
            {
                rt::object!(it = HeapObjectIterator::construct(isolate.heap_mut(), HeapObjectsFiltering::NoFiltering));
                let mut o = it.next();
                while !o.is_null() {
                    'next: {
                        if clear_recompilable_data && is_shared_function_info_heap_object(o) {
                            let shared = cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(o);
                            if is_script_heap_object(shared.script())
                                && matches!(
                                    cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).type_(),
                                    ScriptType::Extension
                                )
                            {
                                // Don't clear extensions, they cannot be recompiled.
                                break 'next;
                            }
                            if shared.can_discard_compiled(Ptr::null()) {
                                sfis_to_clear.emplace_back_with_2_args_3(shared, isolate);
                            }
                        } else if is_js_regexp_heap_object(o) {
                            let regexp = cast::<JSRegExp, HeapObject, _, Tagged<JSRegExp>>(o);
                            if regexp.has_data() {
                                let data = regexp.data(IsolateForSandbox::from_isolate(isolate));
                                if data.has_compiled_code() {
                                    data.discard_compiled_code_for_serialization();
                                }
                            }
                        }
                    }
                    o = it.next();
                }
            }
            // Clear the cached js-to-wasm wrappers.
            isolate.heap_mut().set_js_to_wasm_wrappers_2(isolate.heap_mut().empty_protected_weak_fixed_array());
            // Must happen after heap iteration since SFI::discard_compiled may allocate.
            let begin = sfis_to_clear.begin_mut();
            let end = sfis_to_clear.end_mut();
            while !eq_wrap_iter(begin, end) {
                let shared = <DirectHandle<SharedFunctionInfo>>::from_handle(*begin.deref());
                if shared.can_discard_compiled(Ptr::null()) {
                    SharedFunctionInfo::discard_compiled(isolate, shared);
                }
                begin.inc();
            }
        }
        // Clear JSFunctions.
        {
            rt::object!(it = HeapObjectIterator::construct(isolate.heap_mut(), HeapObjectsFiltering::NoFiltering));
            let mut o = it.next();
            while !o.is_null() {
                'next: {
                    if !is_js_function_heap_object(o) {
                        break 'next;
                    }
                    let fun = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(o);
                    fun.complete_inobject_slack_tracking_if_active(isolate);
                    let shared = fun.shared();
                    if is_script_heap_object(shared.script())
                        && matches!(
                            cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()).type_(),
                            ScriptType::Extension
                        )
                    {
                        // Don't clear extensions, they cannot be recompiled.
                        break 'next;
                    }
                    // Also, clear out feedback vectors and recompilable code.
                    if fun.can_discard_compiled(IsolateForSandbox::from_isolate(isolate)) {
                        fun.update_code(
                            isolate,
                            isolate.builtins().code_handle(builtin::CompileLazy).deref(),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    if !is_undefined(fun.raw_feedback_cell().value().base) {
                        fun.raw_feedback_cell().set_value(
                            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                }
                o = it.next();
            }
        }
        // PendingOptimizeTable also contains BytecodeArray, we need to clear the
        // recompilable code same as above.
        let roots = ReadOnlyRoots::from_isolate(isolate);
        isolate.heap_mut().set_functions_marked_for_manual_optimization_2(TaggedObject::from_tagged_impl(
            roots.undefined_value().base.base.base,
        ));
        isolate.heap_mut().set_functions_marked_for_disabled_eager_inlining_2(TaggedObject::from_tagged_impl(
            roots.undefined_value().base.base.base,
        ));
        // Check if there are any asm.js / wasm functions on the heap.
        // These cannot be serialized due to restrictions with the js-to-wasm
        // wrapper. A tiered-up wrapper would have to be replaced with a generic
        // wrapper which isn't supported. For asm.js there also isn't any support
        // for the generic wrapper at all.
        rt::object!(it = HeapObjectIterator::construct(isolate.heap_mut(), HeapObjectsFiltering::FilterUnreachable));
        let mut o = it.next();
        while !o.is_null() {
            if is_js_function_heap_object(o) {
                let fun = cast::<JSFunction, HeapObject, _, Tagged<JSFunction>>(o);
                if fun.shared().has_wasm_exported_function_data(IsolateForSandbox::from_isolate(isolate)) {
                    fatal!(c"Exported WebAssembly functions are not supported in snapshots");
                }
            }
            o = it.next();
        }
    }

    pub unsafe fn serialize_deserialize_and_verify_for_testing(
        isolate: Ptr<Isolate>,
        default_context: DirectHandle<Context>,
    ) {
        rt::scoped!(
            UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            auto_delete_serialized_data = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::new()
        );
        isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::SnapshotCreator);
        // Test serialization.
        let mut serialized_data: StartupData;
        {
            let safepoint_kind: SafepointKind =
                if isolate.has_shared_space() { SafepointKind::Global } else { SafepointKind::Isolate };
            rt::object!(safepoint_scope = SafepointScope::construct(isolate, safepoint_kind));
            let no_gc = DisallowGarbageCollection::new();
            let flags = Flags::<u32, u32, u32>::with_mask(
                Self::ALLOW_UNKNOWN_EXTERNAL_REFERENCES_FOR_TESTING
                    | Self::ALLOW_ACTIVE_ISOLATE_FOR_TESTING
                    | Self::RECONSTRUCT_READ_ONLY_AND_SHARED_OBJECT_CACHES_FOR_TESTING,
            );
            rt::scoped!(
                VectorContextTagged,
                contexts = VectorContextTagged::from_initializer_list(initializer_list::of(&[default_context.deref()]))
            );
            rt::scoped!(vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>, callbacks = vector::from_initializer_list(initializer_list::of(&[SerializeEmbedderFieldsCallback::new(SerializeInternalFieldsCallback::new(None, Ptr::null()), SerializeContextDataCallback::new(None, Ptr::null()), SerializeAPIWrapperCallback::new(None, Ptr::null()))])));
            serialized_data = Self::create(isolate, contexts.p(), callbacks.p(), safepoint_scope, no_gc.p(), flags);
            auto_delete_serialized_data.reset_with_ptr(serialized_data.data);
        }
        // The shared heap is verified on Heap teardown, which performs a global
        // safepoint. Both isolate and new_isolate are running in the same thread, so
        // park isolate before running new_isolate to avoid deadlock.
        isolate.main_thread_local_isolate().execute_main_thread_while_parked(
            SerializeDeserializeAndVerifyForTestingClosure { serialized_data: serialized_data.p() },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDeserializeAndVerifyForTestingClosure {
    pub serialized_data: Ptr<StartupData>,
}

impl SerializeDeserializeAndVerifyForTestingClosure {
    #[inline]
    pub unsafe fn call(&self) {
        // Test deserialization.
        let new_isolate = Isolate::make();
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, array_buffer_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
        {
            // Set serializer_enabled() to not install extensions and experimental
            // natives on the new isolate.
            // TODO(v8:10416): This should be a separate setting on the isolate.
            new_isolate.enable_serializer();
            new_isolate.enter();
            new_isolate.set_snapshot_blob(self.serialized_data);
            new_isolate.set_array_buffer_allocator(array_buffer_allocator.get());
            check!(Snapshot::initialize(new_isolate), c"Snapshot::Initialize(new_isolate)");
            let _scope = rt::scoped(HandleScope::new(new_isolate));
            let new_native_context = <DirectHandle<Context>>::from_direct_handle_native_context(
                new_isolate.bootstrapper().create_environment_for_testing(),
            );
            check!(
                is_native_context_heap_object(new_native_context.deref().base),
                c"IsNativeContext(*new_native_context)"
            );
        }
        new_isolate.exit();
        Isolate::delete(new_isolate);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Snapshot {
    /// Serializes the given isolate and contexts. Each context may have an
    /// associated callback to serialize internal fields. The default context must
    /// be passed at index 0.
    pub unsafe fn create(
        isolate: Ptr<Isolate>,
        contexts: Ptr<VectorContextTagged>,
        embedder_fields_serializers: Ptr<
            vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>,
        >,
        safepoint_scope: Ptr<SafepointScope>,
        no_gc: Ptr<DisallowGarbageCollection>,
        flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC411.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC411.p().raw(),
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
                c"V8.SnapshotCreate".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCreate".p(),
                h,
            );
        }
        // DCHECK_EQ(contexts->size(), embedder_fields_serializers.size());
        // DCHECK_GT(contexts->size(), 0);
        let _scope = rt::scoped(HandleScope::new(isolate));
        flags.bitor_assign(Self::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS);
        let num_contexts = contexts.size() as i32;
        let profile = V8_FLAGS.profile_deserialization.to_value();
        let timer = ElapsedTimer::new();
        let mut ro_ms: f64 = 0.0;
        let mut startup_ms: f64 = 0.0;
        let mut shared_heap_ms: f64 = 0.0;
        rt::scoped!(vector<f64, allocator<f64>>, context_ms = vector::<f64, allocator<f64>>::with_n_and_value_2(num_contexts as usize, Ptr::to(&mut 0.0)));
        if profile {
            timer.start();
        }
        rt::object!(read_only_serializer = ReadOnlySerializer::construct(isolate, flags));
        read_only_serializer.serialize();
        if profile {
            ro_ms += timer.elapsed().in_milliseconds_f();
        }
        // TODO(v8:6593): generalize rehashing, and remove this flag.
        let mut can_be_rehashed = read_only_serializer.can_be_rehashed();
        rt::object!(shared_heap_serializer = SharedHeapSerializer::construct(isolate, flags));
        if profile {
            timer.restart();
        }
        rt::object!(startup_serializer = StartupSerializer::construct(isolate, flags, shared_heap_serializer));
        startup_serializer.serialize_strong_references(no_gc);
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
        }
        // Serialize each context with a new serializer.
        rt::scoped!(
            vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>,
            context_snapshots = vector::<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>::new()
        );
        context_snapshots.reserve(num_contexts as usize);
        rt::scoped!(vector<i32, allocator<i32>>, context_allocation_sizes = vector::<i32, allocator<i32>>::new());
        for i in 0..num_contexts {
            if profile {
                timer.restart();
            }
            rt::object!(
                context_serializer = ContextSerializer::construct(
                    isolate,
                    flags,
                    startup_serializer,
                    *embedder_fields_serializers.index(i as usize)
                )
            );
            context_serializer.serialize(contexts.at_mut(i as usize), no_gc);
            can_be_rehashed = can_be_rehashed && context_serializer.can_be_rehashed();
            context_snapshots.push_back_move({
                let p = rt::operator_new(size_of::<SnapshotData>()).cast::<SnapshotData>();
                p.construct(context_serializer.cast());
                p
            });
            if profile {
                *context_ms.index_mut(i as usize).m() = timer.elapsed().in_milliseconds_f();
            }
            if V8_FLAGS.serialization_statistics.to_value() {
                context_allocation_sizes.push_back_move(context_serializer.total_allocation_size());
            }
        }
        if profile {
            timer.restart();
        }
        startup_serializer.serialize_weak_references_and_deferred();
        can_be_rehashed = can_be_rehashed && startup_serializer.can_be_rehashed();
        startup_serializer.check_no_dirty_finalization_registries();
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        shared_heap_serializer.finalize_serialization();
        can_be_rehashed = can_be_rehashed && shared_heap_serializer.can_be_rehashed();
        if profile {
            shared_heap_ms += timer.elapsed().in_milliseconds_f();
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            rt::dcheck!(Serializer::total_allocation_size(&*read_only_serializer) != 0);
            rt::dcheck!(Serializer::total_allocation_size(&*startup_serializer) != 0);
            // The shared heap snapshot can be empty, no problem.
            // DCHECK_NE(shared_heap_serializer.total_allocation_size(), 0);
            let mut per_isolate_allocation_size = startup_serializer.total_allocation_size();
            let per_process_allocation_size = read_only_serializer.total_allocation_size();
            // TODO(jgruber): At snapshot-generation time we don't know whether the
            // shared heap snapshot will actually be shared at runtime, or if it will
            // be deserialized into each isolate. Conservatively account to per-isolate
            // memory here.
            per_isolate_allocation_size =
                per_isolate_allocation_size.wrapping_add(shared_heap_serializer.total_allocation_size());
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"Deserialization will allocate:\n".p(), rt::va!());
            printf(c"%10d bytes per process\n".p(), rt::va!(per_process_allocation_size));
            printf(c"%10d bytes per isolate\n".p(), rt::va!(per_isolate_allocation_size));
            for i in 0..num_contexts {
                // DCHECK_NE(context_allocation_sizes[i], 0);
                printf(
                    c"%10d bytes per context #%d\n".p(),
                    rt::va!(*context_allocation_sizes.index_mut(i as usize), i),
                );
            }
            printf(c"\n".p(), rt::va!());
        }
        if profile {
            timer.restart();
        }
        rt::object!(read_only_snapshot = SnapshotData::construct(read_only_serializer.cast()));
        if profile {
            ro_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        rt::object!(shared_heap_snapshot = SnapshotData::construct(shared_heap_serializer.cast()));
        if profile {
            shared_heap_ms += timer.elapsed().in_milliseconds_f();
            timer.restart();
        }
        rt::object!(startup_snapshot = SnapshotData::construct(startup_serializer.cast()));
        if profile {
            startup_ms += timer.elapsed().in_milliseconds_f();
            printf(
                c"[Serializing read-only space (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(read_only_snapshot.raw_data().length(), ro_ms),
            );
            printf(
                c"[Serializing isolate (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(startup_snapshot.raw_data().length(), startup_ms),
            );
            printf(
                c"[Serializing shared heap (%d bytes) took %0.3f ms]\n".p(),
                rt::va!(shared_heap_snapshot.raw_data().length(), shared_heap_ms),
            );
            for i in 0..num_contexts {
                printf(
                    c"[Serializing context #%d (%d bytes) took %0.3f ms]\n".p(),
                    rt::va!(
                        i,
                        (*context_snapshots.index_mut(i as usize)).raw_data().length(),
                        *context_ms.index_mut(i as usize)
                    ),
                );
            }
        }
        let mut result = SnapshotImpl::create_snapshot_blob(
            startup_snapshot,
            read_only_snapshot,
            shared_heap_snapshot,
            context_snapshots.p(),
            can_be_rehashed,
        );
        let begin = context_snapshots.begin_mut();
        let end = context_snapshots.end_mut();
        while !eq_wrap_iter(begin, end) {
            let ptr = *begin.deref();
            if !ptr.is_null() {
                ptr.delete();
            }
            begin.inc();
        }
        check!(Self::verify_checksum(result.p()), c"Snapshot::VerifyChecksum(&result)");
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC411: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
impl SnapshotImpl {
    pub unsafe fn create_snapshot_blob(
        startup_snapshot_in: Ptr<SnapshotData>,
        read_only_snapshot_in: Ptr<SnapshotData>,
        shared_heap_snapshot_in: Ptr<SnapshotData>,
        context_snapshots_in: Ptr<vector<Ptr<SnapshotData>, allocator<Ptr<SnapshotData>>>>,
        can_be_rehashed: bool,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC537.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC537.p().raw(),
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
                c"V8.SnapshotCompress".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCompress".p(),
                h,
            );
        }
        // Have these separate from snapshot_in for compression, since we need to
        // access the compressed data as well as the uncompressed reservations.
        let startup_snapshot = startup_snapshot_in;
        let read_only_snapshot = read_only_snapshot_in;
        let shared_heap_snapshot = shared_heap_snapshot_in;
        let context_snapshots = context_snapshots_in;
        let num_contexts = context_snapshots.size() as u32;
        let read_only_offset = Self::read_only_snapshot_offset(num_contexts as i32);
        let mut total_length = read_only_offset as usize;
        total_length = total_length.wrapping_add(read_only_snapshot.raw_data().length() as usize);
        total_length = total_length.wrapping_add(startup_snapshot.raw_data().length() as usize);
        total_length = total_length.wrapping_add(shared_heap_snapshot.raw_data().length() as usize);
        for context_snapshot in rt::values(context_snapshots.begin().__i, context_snapshots.end().__i) {
            total_length = total_length.wrapping_add(context_snapshot.raw_data().length() as usize);
        }
        let total_length_int = checked_cast_i32_usize(total_length);
        let data = rt::operator_new_array(rt::array_size::<i8>(total_length_int as usize, 0)).cast::<i8>();
        // Zero out pre-payload data. Part of that is only used for padding.
        rt::memset(data.cast::<rt::c_void>(), 0i32, read_only_offset as usize);
        Self::set_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET, num_contexts);
        Self::set_header_value(data, Self::REHASHABILITY_OFFSET, if can_be_rehashed { 1i32 } else { 0i32 } as u32);
        // Write version string into snapshot data.
        rt::memset_inline(
            data.offset(Self::VERSION_STRING_OFFSET as isize).cast::<rt::c_void>(),
            0i32,
            Self::VERSION_STRING_LENGTH as usize,
        );
        Version::get_string(Vector::with_data(
            data.offset(Self::VERSION_STRING_OFFSET as isize),
            Self::VERSION_STRING_LENGTH as usize,
        ));
        let mut payload_offset = read_only_offset;
        // Read-only snapshot first, so it's close to the start of the blob.
        // When the blob is page-aligned in the executable, this allows the
        // RO space image within it to also be page-aligned.
        rt::dcheck!(payload_offset == read_only_offset);
        let mut payload_length = read_only_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            read_only_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        Self::set_header_value(
            data,
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            checksum(vector_of_with_size(data.offset(payload_offset as isize).cast(), payload_length as usize)),
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"Snapshot blob consists of:\n".p(), rt::va!());
            printf(c"%10d bytes for read-only\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Startup snapshot (isolate-specific data).
        Self::set_header_value(data, Self::STARTUP_OFFSET_OFFSET, payload_offset);
        payload_length = startup_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            startup_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            printf(c"%10d bytes for startup\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Shared heap.
        Self::set_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET, payload_offset);
        payload_length = shared_heap_snapshot.raw_data().length() as u32;
        copy_bytes(
            data.offset(payload_offset as isize),
            shared_heap_snapshot.raw_data().begin().cast(),
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_value() {
            // These prints must match the regexp in test/memory/Memory.json
            printf(c"%10d bytes for shared heap\n".p(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Context snapshots (context-specific data).
        for i in 0..num_contexts {
            Self::set_header_value(data, Self::context_snapshot_offset_offset(i as i32), payload_offset);
            let context_snapshot = *context_snapshots.index(i as usize);
            payload_length = context_snapshot.raw_data().length() as u32;
            copy_bytes(
                data.offset(payload_offset as isize),
                context_snapshot.raw_data().begin().cast(),
                payload_length as usize,
            );
            if V8_FLAGS.serialization_statistics.to_value() {
                // These prints must match the regexp in test/memory/Memory.json
                printf(c"%10d bytes for context #%d\n".p(), rt::va!(payload_length, i));
            }
            payload_offset = payload_offset.wrapping_add(payload_length);
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            printf(c"\n".p(), rt::va!());
        }
        rt::dcheck!(total_length == payload_offset as usize);
        let mut result = StartupData { data, raw_size: total_length_int };
        Self::set_header_value(data, Self::CHECKSUM_OFFSET, checksum(Self::checksummed_content(result.p())));
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC537: rt::Global<isize> = rt::Global::new(0);

impl SnapshotImpl {
    pub unsafe fn extract_num_contexts(data: Ptr<StartupData>) -> u32 {
        Self::get_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET)
    }
}

impl Snapshot {
    pub unsafe fn get_expected_checksum(data: Ptr<StartupData>) -> u32 {
        SnapshotImpl::get_header_value(data, SnapshotImpl::CHECKSUM_OFFSET)
    }

    pub unsafe fn calculate_checksum(data: Ptr<StartupData>) -> u32 {
        checksum(SnapshotImpl::checksummed_content(data))
    }

    pub unsafe fn verify_checksum(data: Ptr<StartupData>) -> bool {
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        let expected = Self::get_expected_checksum(data);
        let result = Self::calculate_checksum(data);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Verifying snapshot checksum took %0.3f ms]\n".p(), rt::va!(ms));
        }
        result == expected
    }
}

impl SnapshotImpl {
    pub unsafe fn extract_context_offset(data: Ptr<StartupData>, index: u32) -> u32 {
        // Extract the offset of the context at a given index from the StartupData,
        // and check that it is within bounds.
        let context_offset = Self::get_header_value(data, Self::context_snapshot_offset_offset(index as i32));
        check_lt!(context_offset, data.raw_size as u32, c"context_offset < static_cast<uint32_t>(data->raw_size)");
        context_offset
    }
}

impl Snapshot {
    pub unsafe fn extract_rehashability(data: Ptr<StartupData>) -> bool {
        let rehashability = SnapshotImpl::get_header_value(data, SnapshotImpl::REHASHABILITY_OFFSET);
        check_implies!(rehashability != 0, rehashability == 1, c"rehashability != 0 implies rehashability == 1");
        rehashability != 0
    }

    pub unsafe fn extract_read_only_snapshot_checksum(data: Ptr<StartupData>) -> u32 {
        SnapshotImpl::get_header_value(data, SnapshotImpl::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET)
    }
}

pub unsafe fn extract_data(snapshot: Ptr<StartupData>, start_offset: u32, end_offset: u32) -> Vector<u8> {
    check_lt!(start_offset, end_offset, c"start_offset < end_offset");
    let _cmp = cmp_lt_impl(end_offset, snapshot.raw_size);
    rt::check!(_cmp, v8_fatal, c"end_offset < snapshot->raw_size");
    let length = end_offset.wrapping_sub(start_offset);
    let data = snapshot.data.offset(start_offset as isize).cast::<u8>();
    Vector::with_data(data, length as usize)
}

impl SnapshotImpl {
    // DCHECK(Snapshot::SnapshotIsValid(data));
    pub unsafe fn extract_startup_data(data: Ptr<StartupData>) -> Vector<u8> {
        extract_data(
            data,
            Self::get_header_value(data, Self::STARTUP_OFFSET_OFFSET),
            Self::get_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET),
        )
    }

    pub unsafe fn extract_read_only_data(data: Ptr<StartupData>) -> Vector<u8> {
        // DCHECK(Snapshot::SnapshotIsValid(data));
        let num_contexts = Self::extract_num_contexts(data);
        extract_data(
            data,
            Self::read_only_snapshot_offset(num_contexts as i32),
            Self::get_header_value(data, Self::STARTUP_OFFSET_OFFSET),
        )
    }

    // DCHECK(Snapshot::SnapshotIsValid(data));
    pub unsafe fn extract_shared_heap_data(data: Ptr<StartupData>) -> Vector<u8> {
        extract_data(
            data,
            Self::get_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET),
            Self::get_header_value(data, Self::context_snapshot_offset_offset(0)),
        )
    }

    pub unsafe fn extract_context_data(data: Ptr<StartupData>, index: u32) -> Vector<u8> {
        let num_contexts = Self::extract_num_contexts(data);
        check_lt!(index, num_contexts, c"index < num_contexts");
        let context_offset = Self::extract_context_offset(data, index);
        let next_context_offset: u32;
        if index == num_contexts.wrapping_sub(1) {
            next_context_offset = data.raw_size as u32;
        } else {
            next_context_offset = Self::extract_context_offset(data, index.wrapping_add(1));
            let _cmp = cmp_lt_impl(next_context_offset, data.raw_size);
            rt::check!(_cmp, v8_fatal, c"next_context_offset < data->raw_size");
        }
        let context_data = data.data.offset(context_offset as isize).cast::<u8>();
        let context_length = next_context_offset.wrapping_sub(context_offset);
        Vector::with_data(context_data, context_length as usize)
    }

    pub unsafe fn check_version(data: Ptr<StartupData>) {
        if !Snapshot::version_is_valid(data) {
            rt::local!(version, [i8; Self::VERSION_STRING_LENGTH as usize]);
            rt::memset_inline(version.cast::<rt::c_void>(), 0i32, Self::VERSION_STRING_LENGTH as usize);
            check_lt!(
                Self::VERSION_STRING_OFFSET + Self::VERSION_STRING_LENGTH,
                data.raw_size as u32,
                c"kVersionStringOffset + kVersionStringLength < static_cast<uint32_t>(data->raw_size)"
            );
            Version::get_string(Vector::with_data(version.cast(), Self::VERSION_STRING_LENGTH as usize));
            v8_fatal(c"Version mismatch between V8 binary and snapshot.\n#   V8 binary version: %.*s\n#    Snapshot version: %.*s\n# The snapshot consists of %d bytes and contains %d context(s).".p(), rt::va!(Self::VERSION_STRING_LENGTH, version.cast::<i8>(), Self::VERSION_STRING_LENGTH, data.data.offset(Self::VERSION_STRING_OFFSET as isize), data.raw_size, Self::extract_num_contexts(data)));
        }
    }
}

pub unsafe fn run_extra_code(
    isolate: Ptr<v8_isolate::Isolate>,
    context: Local<v8_context::Context>,
    utf8_source: Ptr<i8>,
    name: Ptr<i8>,
) -> bool {
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut source_string = Local::<String>::new();
    if !String::new_from_utf8(isolate, utf8_source, NewStringType::Normal, -1).to_local(source_string.p()) {
        return false;
    }
    let resource_name =
        Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1)).to_local_checked();
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::from_local(resource_name),
            0,
            0,
            false,
            -1,
            Local::new(),
            false,
            false,
            false,
            Local::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(source_string, origin, Ptr::null(), Ptr::null())
    );
    let mut script = Local::<v8_script::Script>::new();
    if !ScriptCompiler::compile(context, source.p(), ScriptCompiler::NO_COMPILE_OPTIONS, NoCacheReason::NoCacheNoReason)
        .to_local(script.p())
    {
        return false;
    }
    if script.run(context).is_empty() {
        return false;
    }
    check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
    true
}

pub unsafe fn create_snapshot_data_blob_internal_snapshot_creator(
    function_code_handling: FunctionCodeHandling,
    embedded_source: Ptr<i8>,
    snapshot_creator: Ptr<SnapshotCreator>,
    serializer_flags: Flags<u32, u32, u32>,
) -> StartupData {
    let creator = SnapshotCreatorImpl::from_snapshot_creator(snapshot_creator);
    {
        let v8_isolate = creator.isolate().cast::<v8_isolate::Isolate>();
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(v8_isolate));
        let context = v8_context::Context::make(
            v8_isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if !embedded_source.is_null() && !run_extra_code(v8_isolate, context, embedded_source, c"<embedded>".p()) {
            return StartupData { data: Ptr::null(), raw_size: 0 };
        }
        creator.set_default_context(
            Utils::open_direct_handle_context(context.deref()),
            SerializeEmbedderFieldsCallback::new(
                SerializeInternalFieldsCallback::new(None, Ptr::null()),
                SerializeContextDataCallback::new(None, Ptr::null()),
                SerializeAPIWrapperCallback::new(None, Ptr::null()),
            ),
        );
    }
    creator.create_blob(function_code_handling, serializer_flags)
}

pub unsafe fn create_snapshot_data_blob_internal(
    function_code_handling: FunctionCodeHandling,
    embedded_source: Ptr<i8>,
    serializer_flags: Flags<u32, u32, u32>,
) -> StartupData {
    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, array_buffer_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = array_buffer_allocator.get();
    rt::object!(creator = SnapshotCreator::construct(create_params));
    create_snapshot_data_blob_internal_snapshot_creator(
        function_code_handling,
        embedded_source,
        creator,
        serializer_flags,
    )
}

pub unsafe fn create_snapshot_data_blob_internal_for_inspector_test(
    function_code_handling: FunctionCodeHandling,
    embedded_source: Ptr<i8>,
) -> StartupData {
    create_snapshot_data_blob_internal(function_code_handling, embedded_source, Snapshot::DEFAULT_SERIALIZER_FLAGS)
}

pub unsafe fn warm_up_snapshot_data_blob_internal(
    mut cold_snapshot_blob: StartupData,
    warmup_source: Ptr<i8>,
) -> StartupData {
    check!(
        cold_snapshot_blob.raw_size > 0 && !cold_snapshot_blob.data.is_null(),
        c"cold_snapshot_blob.raw_size > 0 && cold_snapshot_blob.data != nullptr"
    );
    check_not_null!(warmup_source, c"(warmup_source) != nullptr");
    // Use following steps to create a warmed up snapshot blob from a cold one:
    //  - Create a new isolate from the cold snapshot.
    //  - Create a new context to run the warmup script. This will trigger
    //    compilation of executed functions.
    //  - Create a new context. This context will be unpolluted.
    //  - Serialize the isolate and the second context into a new snapshot blob.

    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(params = CreateParams::construct());
    params.m().snapshot_blob = cold_snapshot_blob.p();
    params.m().array_buffer_allocator = allocator.get();
    rt::object!(snapshot_creator = SnapshotCreator::construct(params));
    let isolate = snapshot_creator.get_isolate();
    {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = v8_context::Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        if !run_extra_code(isolate, context, warmup_source, c"<warm-up>".p()) {
            return StartupData { data: Ptr::null(), raw_size: 0 };
        }
    }
    {
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        isolate.context_disposed_notification_context_dependants(ContextDependants::NoDependants);
        let context = v8_context::Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        snapshot_creator.set_default_context(
            context,
            SerializeInternalFieldsCallback::new(None, Ptr::null()),
            SerializeContextDataCallback::new(None, Ptr::null()),
            SerializeAPIWrapperCallback::new(None, Ptr::null()),
        );
    }
    snapshot_creator.create_blob(FunctionCodeHandling::Keep)
}

impl SnapshotCreatorImpl {
    pub unsafe fn init_internal(&self, blob: Ptr<StartupData>) {
        self.isolate.enable_serializer();
        self.isolate.enter();
        if !blob.is_null() && blob.raw_size > 0 {
            self.isolate.set_snapshot_blob(blob);
            Snapshot::initialize(self.isolate);
        } else {
            self.isolate.init_without_snapshot();
        }
        self.isolate.baseline_batch_compiler().set_enabled(false);
        // Reserve a spot for the default context s.t. the call sequence of
        // set_default_context / add_context remains independent.
        self.contexts.push_back(Ptr::to(&mut SerializableContext::new()));
        // DCHECK_EQ(contexts.size(), DEFAULT_CONTEXT_INDEX + 1);
    }

    /// This ctor is used for internal usages:
    /// 1. %ProfileCreateSnapshotDataBlob(): Needs to hook into an existing
    ///    Isolate.
    ///
    /// TODO(v8:14490): Refactor 1. to go through the public API and simplify this
    /// part of the internal snapshot creator.
    pub unsafe fn construct_with_isolate_and_api_external_references(
        &self,
        isolate: Ptr<Isolate>,
        api_external_references: Ptr<isize>,
        existing_blob: Ptr<StartupData>,
        owns_isolate: bool,
    ) {
        self.m().owns_isolate = owns_isolate;
        self.m().isolate = if isolate.is_null() { Isolate::make() } else { isolate };
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_ptr(
                ArrayBufferAllocator::new_default_allocator(),
            );
        self.m().contexts = vector::<SerializableContext, allocator<SerializableContext>>::new();
        rt::dcheck!(!self.isolate.is_null());
        self.isolate.set_array_buffer_allocator(self.array_buffer_allocator.get());
        self.isolate.set_api_external_references(api_external_references);
        self.init_internal(if !existing_blob.is_null() { existing_blob } else { Snapshot::default_snapshot_blob() });
    }

    pub unsafe fn construct(&self, params: Ptr<CreateParams>) {
        self.construct_with_isolate_and_owns_isolate(Isolate::make(), true, params);
    }

    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, params: Ptr<CreateParams>) {
        self.construct_with_isolate_and_owns_isolate(isolate, false, params);
    }

    pub unsafe fn construct_with_isolate_and_owns_isolate(
        &self,
        isolate: Ptr<Isolate>,
        owns_isolate: bool,
        params: Ptr<CreateParams>,
    ) {
        self.m().owns_isolate = owns_isolate;
        self.m().isolate = isolate;
        self.m().array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::new();
        self.m().contexts = vector::<SerializableContext, allocator<SerializableContext>>::new();
        {
            rt::scoped!(
                shared_ptr<ArrayBufferAllocator>,
                allocator = shared_ptr::new_copy(params.array_buffer_allocator_shared)
            );
            if allocator.to_bool() {
                check!(
                    params.array_buffer_allocator.is_null() || params.array_buffer_allocator == allocator.get(),
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                self.isolate.set_array_buffer_allocator(allocator.get());
                self.isolate.set_array_buffer_allocator_shared(shared_ptr::new_move(allocator.p()));
            } else {
                check_not_null!(params.array_buffer_allocator, c"(params.array_buffer_allocator) != nullptr");
                self.isolate.set_array_buffer_allocator(params.array_buffer_allocator);
            }
        }
        self.isolate.set_api_external_references(params.external_references);
        let mut cpp_heap = params.cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = Ptr::to(
                &mut rt::scoped(CppHeap::create(
                    V8::get_current_platform(),
                    Ptr::to(
                        &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(
                            &mut rt::scoped(VectorCustomSpaceBase::new()).0,
                        )))
                        .0,
                    ),
                ))
                .0,
            )
            .release();
        }
        self.isolate.heap_mut().configure_heap(params.constraints.p(), cpp_heap);
        self.init_internal(if !params.snapshot_blob.is_null() {
            params.snapshot_blob
        } else {
            Snapshot::default_snapshot_blob()
        });
    }

    pub unsafe fn destroy(&self) {
        if self.isolate.heap_mut().read_only_space().writable() {
            // Finalize the RO heap in order to leave the Isolate in a consistent state.
            self.isolate.read_only_heap().on_create_heap_objects_complete(self.isolate);
        }
        // Destroy leftover global handles (i.e. if create_blob was never called).
        let mut i: usize = 0;
        while i < self.contexts.size() {
            rt::dcheck!(!self.created());
            GlobalHandles::destroy_with_location(self.contexts.index_mut(i).handle_location);
            self.contexts.index_mut(i).m().handle_location = Ptr::null();
            i += 1;
        }
        self.isolate.exit();
        if self.owns_isolate {
            Isolate::delete(self.isolate);
        }
        self.contexts.destroy();
        self.array_buffer_allocator.destroy::<(), (), (), ()>();
    }

    pub unsafe fn set_default_context(
        &self,
        context: DirectHandle<NativeContext>,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        // DCHECK(contexts[DEFAULT_CONTEXT_INDEX].handle_location == nullptr);
        // DCHECK(!context.is_null());
        rt::dcheck!(!self.created());
        check!(self.isolate.heap_mut().contains(context.deref().base), c"isolate_->heap()->Contains(*context)");
        self.contexts.index_mut(Self::DEFAULT_CONTEXT_INDEX).m().handle_location =
            self.isolate.global_handles().create(context.deref()).base.location();
        self.contexts.index_mut(Self::DEFAULT_CONTEXT_INDEX).m().callback = callback;
    }

    pub unsafe fn add_context(
        &self,
        context: DirectHandle<NativeContext>,
        mut callback: SerializeEmbedderFieldsCallback,
    ) -> usize {
        // DCHECK(!context.is_null());
        rt::dcheck!(!self.created());
        check!(self.isolate.heap_mut().contains(context.deref().base), c"isolate_->heap()->Contains(*context)");
        let index = self.contexts.size().wrapping_sub(Self::FIRST_ADDTL_CONTEXT_INDEX);
        self.contexts.emplace_back_serializable_context(
            self.isolate.global_handles().create(context.deref()).base.location(),
            callback.p(),
        );
        index
    }

    pub unsafe fn add_data_native_context(&self, context: DirectHandle<NativeContext>, object: usize) -> usize {
        check!(self.isolate.heap_mut().contains(context.deref().base), c"isolate_->heap()->Contains(*context)");
        rt::dcheck!(object != NULL_ADDRESS);
        rt::dcheck!(!self.created());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let obj =
            DirectHandle::<Object, Handle<Object>>::with_object_object(TaggedObject::with_usize(object), self.isolate);
        let mut list: DirectHandle<ArrayList> = if !is_array_list(context.serialized_objects()) {
            ArrayList::make_isolate(self.isolate, 1, AllocationType::Young)
        } else {
            direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
                cast::<ArrayList, HeapObject, _, Tagged<ArrayList>>(context.serialized_objects()),
                self.isolate,
            )
        };
        let index = *Ptr::to(&mut list.ulength()).value_move() as usize;
        list = ArrayList::add_object(self.isolate, list, obj, AllocationType::Young);
        context.set_serialized_objects(list.deref().base);
        index
    }

    pub unsafe fn add_data(&self, object: usize) -> usize {
        rt::dcheck!(object != NULL_ADDRESS);
        rt::dcheck!(!self.created());
        let _scope = rt::scoped(HandleScope::new(self.isolate));
        let obj =
            DirectHandle::<Object, Handle<Object>>::with_object_object(TaggedObject::with_usize(object), self.isolate);
        let mut list: DirectHandle<ArrayList> = if !is_array_list(self.isolate.heap_mut().serialized_objects()) {
            ArrayList::make_isolate(self.isolate, 1, AllocationType::Young)
        } else {
            direct_handle_tagged::<ArrayList, _, Handle_2<ArrayList>>(
                cast::<ArrayList, HeapObject, _, Tagged<ArrayList>>(self.isolate.heap_mut().serialized_objects()),
                self.isolate,
            )
        };
        let index = *Ptr::to(&mut list.ulength()).value_move() as usize;
        list = ArrayList::add_object(self.isolate, list, obj, AllocationType::Young);
        self.isolate.heap_mut().set_serialized_objects_2(list.deref().base);
        index
    }

    pub unsafe fn context_at(&self, i: usize) -> DirectHandle<NativeContext> {
        DirectHandle::from_slot(self.contexts.index(i).handle_location)
    }
}

pub unsafe fn convert_serialized_objects_to_fixed_array(isolate: Ptr<Isolate>) {
    if !is_array_list(isolate.heap_mut().serialized_objects()) {
        isolate.heap_mut().set_serialized_objects_2(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base);
    } else {
        let list = <DirectHandle<ArrayList>>::with_object(
            cast::<ArrayList, HeapObject, _, Tagged<ArrayList>>(isolate.heap_mut().serialized_objects()),
            isolate,
        );
        let elements = ArrayList::to_fixed_array(isolate, list, AllocationType::Young);
        isolate.heap_mut().set_serialized_objects_2(elements.deref().base);
    }
}

pub unsafe fn convert_serialized_objects_to_fixed_array_with_context(
    isolate: Ptr<Isolate>,
    context: DirectHandle<NativeContext>,
) {
    if !is_array_list(context.serialized_objects()) {
        context.set_serialized_objects(ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base);
    } else {
        let list = <DirectHandle<ArrayList>>::with_object(
            cast::<ArrayList, HeapObject, _, Tagged<ArrayList>>(context.serialized_objects()),
            isolate,
        );
        let elements = ArrayList::to_fixed_array(isolate, list, AllocationType::Young);
        context.set_serialized_objects(elements.deref().base);
    }
}

impl SnapshotCreatorImpl {
    pub unsafe fn create_blob(
        &self,
        function_code_handling: FunctionCodeHandling,
        serializer_flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        check!(!self.created(), c"!created()");
        check!(
            !self.contexts.index_mut(Self::DEFAULT_CONTEXT_INDEX).handle_location.is_null(),
            c"contexts_[kDefaultContextIndex].handle_location != nullptr"
        );
        let num_contexts = self.contexts.size();
        let num_additional_contexts = num_contexts.wrapping_sub(1);
        // Create and store lists of embedder-provided data needed during
        // serialization.
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            // Convert list of context-independent data to FixedArray.
            convert_serialized_objects_to_fixed_array(self.isolate);
            // Convert lists of context-dependent data to FixedArray.
            for i in 0..num_contexts {
                convert_serialized_objects_to_fixed_array_with_context(self.isolate, self.context_at(i));
            }
            // We need to store the global proxy size upfront in case we need the
            // bootstrapper to create a global proxy before we deserialize the context.
            let global_proxy_sizes = <DirectHandle<FixedArray>>::from_handle(self.isolate.factory().new_fixed_array(
                num_additional_contexts as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            for i in Self::FIRST_ADDTL_CONTEXT_INDEX..num_contexts {
                global_proxy_sizes.set(
                    (i - Self::FIRST_ADDTL_CONTEXT_INDEX) as u32,
                    Smi::from_int(self.context_at(i).global_proxy().size()),
                );
            }
            self.isolate.heap_mut().set_serialized_global_proxy_sizes_2(global_proxy_sizes.deref());
        }
        // We might rehash strings and re-sort descriptors. Clear the lookup cache.
        self.isolate.descriptor_lookup_cache().clear();
        // If we don't do this then we end up with a stray root pointing at the
        // context even after we have disposed of the context.
        {
            // Note that we need to run a garbage collection without stack at this
            // point, so that all dead objects are reclaimed. This is required to avoid
            // conservative stack scanning and guarantee deterministic behaviour.
            rt::object!(
                stack_scope = EmbedderStackStateScope::construct(
                    self.isolate.heap_mut(),
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    EmbedderStackState::NoHeapPointers
                )
            );
            self.isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::SnapshotCreator);
        }
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            self.isolate.heap_mut().compact_weak_array_lists();
        }
        Snapshot::clear_reconstructable_data_for_serialization(
            self.isolate,
            matches!(function_code_handling, FunctionCodeHandling::Clear),
        );
        let safepoint_kind: SafepointKind =
            if self.isolate.has_shared_space() { SafepointKind::Global } else { SafepointKind::Isolate };
        rt::object!(safepoint_scope = SafepointScope::construct(self.isolate, safepoint_kind));
        let no_gc_from_here_on = DisallowGarbageCollection::new();
        // RO space is usually writable when serializing a snapshot s.t. preceding
        // heap initialization can also extend RO space. There are notable exceptions
        // though, including --stress-snapshot and serializer cctests.
        if self.isolate.heap_mut().read_only_space().writable() {
            // Promote objects from mutable heap spaces to read-only space prior to
            // serialization. Objects can be promoted if a) they are themselves
            // immutable-after-deserialization and b) all objects in the transitive
            // object graph also satisfy condition a).
            ReadOnlyPromotion::promote(self.isolate, safepoint_scope, no_gc_from_here_on.p());
            // When creating the snapshot from scratch, we are responsible for sealing
            // the RO heap here. Note we cannot delegate the responsibility e.g. to
            // Isolate::Init since it should still be possible to allocate into RO
            // space after the Isolate has been initialized, for example as part of
            // Context creation.
            self.isolate.read_only_heap().on_create_heap_objects_complete(self.isolate);
        }
        // Create a vector with all contexts and destroy associated global handles.
        // This is important because serialization visits active global handles as
        // roots, which we don't want for our internal SnapshotCreatorImpl-related
        // data.
        // Note these contexts may be dead after calling Clear(), but will not be
        // collected until serialization completes and the DisallowGarbageCollection
        // scope above goes out of scope.
        rt::scoped!(VectorContextTagged, raw_contexts = VectorContextTagged::new());
        raw_contexts.reserve(num_contexts);
        {
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            for i in 0..num_contexts {
                raw_contexts.push_back_move(<Tagged<Context>>::from_tagged(self.context_at(i).deref()));
                GlobalHandles::destroy_with_location(self.contexts.index_mut(i).handle_location);
                self.contexts.index_mut(i).m().handle_location = Ptr::null();
            }
        }
        // Check that values referenced by global/eternal handles are accounted for.
        rt::object!(handle_checker = SerializedHandleChecker::construct(self.isolate, raw_contexts.p()));
        if !handle_checker.check_global_and_eternal_handles() {
            rt::fatal!(v8_fatal, c"CheckGlobalAndEternalHandles failed");
        }
        // Create a vector with all embedder fields serializers.
        rt::scoped!(vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>, raw_callbacks = vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::new());
        raw_callbacks.reserve(num_contexts);
        for i in 0..num_contexts {
            raw_callbacks.push_back_copy_3(self.contexts.index_mut(i).callback.p());
        }
        self.contexts.clear();
        Snapshot::create(
            self.isolate,
            raw_contexts.p(),
            raw_callbacks.p(),
            safepoint_scope,
            no_gc_from_here_on.p(),
            serializer_flags,
        )
    }

    pub unsafe fn from_snapshot_creator(snapshot_creator: Ptr<SnapshotCreator>) -> Ptr<Self> { snapshot_creator.impl_ }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/snapshot.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
