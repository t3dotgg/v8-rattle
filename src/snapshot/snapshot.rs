// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot.cc, src/snapshot/snapshot.h

use crate::builtin_definitions::builtin;
use crate::imports::strncmp;
use crate::include::{v8_context, v8_isolate, v8_local_handle, v8_script};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::ArrayBufferAllocator;
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_data::Data;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::{ContextDependants, CreateParams};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::{CachedData, ConsumeCodeCacheTask, NoCacheReason, ScriptCompiler, ScriptCompilerSource};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
    FunctionCodeHandling, SerializeAPIWrapperCallback, SerializeContextDataCallback, SerializeInternalFieldsCallback,
    SnapshotCreator, StartupData,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::vector::{VectorContextTagged, VectorCustomSpaceBase, VectorSharedFunctionInfoHandle, vector};
use crate::src::api::api::Utils;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_implies, check_lt_2, check_not_null, cmp_lt_impl_lhs, fatal, v8_fatal};
use crate::src::base::memory::{read_little_endian_value, write_little_endian_value};
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationType, GarbageCollectionReason, INT32_SIZE, POINTER_ALIGNMENT_MASK, UINT32_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::{Call, LocalIsolate};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandles;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{
    EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, HeapObjectIterator, HeapObjectsFiltering,
};
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_promotion::ReadOnlyPromotion;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::{SafepointKind, SafepointScope};
use crate::src::init::bootstrapper::Bootstrapper;
use crate::src::init::v8::V8;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::feedback_vector::{ClosureFeedbackCellArray, FeedbackVector};
use crate::src::objects::fixed_array::{ArrayList, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_array_list, is_js_function_heap_object, is_js_regexp_heap_object, is_native_context_heap_object,
    is_script_heap_object, is_shared_function_info_heap_object,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalProxy;
use crate::src::objects::js_regexp::{IrRegExpData, JSRegExp, RegExpData};
use crate::src::objects::lookup_cache::DescriptorLookupCache;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::{Script, ScriptType};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, TaggedUnionInterpreterData};
use crate::src::objects::union::Union3;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::snapshot::context_deserializer::ContextDeserializer;
use crate::src::snapshot::context_serializer::ContextSerializer;
use crate::src::snapshot::read_only_serializer::ReadOnlySerializer;
use crate::src::snapshot::roots_serializer::RootsSerializer;
use crate::src::snapshot::serializer::Serializer;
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
use crate::src::utils::utils::print_f;
use crate::src::utils::version::Version;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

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

    pub const DEFAULT_SERIALIZER_FLAGS: Flags<u32, u32, u32> =
        Flags::<u32, u32, u32> { mask: 0, _of: std::marker::PhantomData };

    /// To be implemented by the snapshot source.
    #[cfg(any(
        feature = "v8_heap_base_unittests",
        feature = "bigint_shell",
        feature = "dtoa_benchmark",
        feature = "empty_benchmark",
        feature = "libv8_debug_helper.so",
        feature = "metagen"
    ))]
    pub unsafe fn default_snapshot_blob() -> *const StartupData {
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
    pub unsafe fn should_verify_checksum(p0: *const StartupData) -> bool {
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
pub unsafe fn set_snapshot_from_file(p0: *mut StartupData) {
    rt::gap("never defined: v8::internal::SetSnapshotFromFile, src/snapshot/snapshot.h:153")
}

/// The implementation of the API-exposed class SnapshotCreator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotCreatorImpl {
    pub owns_isolate: bool,
    pub isolate: *mut Isolate,
    pub array_buffer_allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub contexts: vector<SerializableContext, allocator<SerializableContext>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializableContext {
    /// A GlobalHandle.
    pub handle_location: *mut usize,
    pub callback: SerializeEmbedderFieldsCallback,
}

impl SerializableContext {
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
    pub unsafe fn with_handle_location(handle_location: *mut usize, callback: SerializeEmbedderFieldsCallback) -> Self {
        Self { handle_location, callback }
    }
}

impl SnapshotCreatorImpl {
    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    pub const DEFAULT_CONTEXT_INDEX: usize = 0;

    pub const FIRST_ADDTL_CONTEXT_INDEX: usize = Self::DEFAULT_CONTEXT_INDEX + 1;

    #[inline]
    pub unsafe fn created(this: *const Self) -> bool {
        vector::<SerializableContext, allocator<SerializableContext>>::size(&raw const (*this).contexts) == 0
    }
}

// The common functionality when building with or without snapshots.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotImpl {
    pub _empty: u8,
}

impl SnapshotImpl {
    #[inline]
    pub unsafe fn get_header_value(data: *const StartupData, offset: u32) -> u32 {
        read_little_endian_value::<u32>(((*data).data as usize).wrapping_add(offset as usize))
    }

    #[inline]
    pub unsafe fn set_header_value(data: *mut i8, offset: u32, value: u32) {
        write_little_endian_value::<u32>((data as usize).wrapping_add(offset as usize), value);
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
    pub unsafe fn checksummed_content(data: *const StartupData) -> ConstVector<u8> {
        // The hashed region is everything but the header slots up-to-and-including
        // the checksum slot itself.
        // TODO(jgruber): We currently exclude #contexts and rehashability. This
        // seems arbitrary and I think we could shuffle header slot order around to
        // include them, just for consistency.
        const { assert!(Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET == Self::CHECKSUM_OFFSET + UINT32_SIZE as u32) };
        let checksum_start = Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET;
        ConstVector::with_data(
            (*data).data.offset(checksum_start as isize) as *const u8,
            ((*data).raw_size as u32).wrapping_sub(checksum_start) as usize,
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

pub unsafe fn maybe_decompress(ret: *mut SnapshotData, isolate: *mut Isolate, snapshot_data: ConstVector<u8>) {
    *ret = SnapshotData::new(snapshot_data);
}

impl Snapshot {
    // ---------------- Helper methods ------------------------------------------

    pub unsafe fn has_context_snapshot(isolate: *mut Isolate, index: usize) -> bool {
        // Do not use snapshots if the isolate is used to create snapshots.
        let blob = Isolate::snapshot_blob(isolate);
        if blob.is_null() {
            return false;
        }
        if (*blob).data.is_null() {
            return false;
        }
        let num_contexts = SnapshotImpl::extract_num_contexts(blob) as usize;
        index < num_contexts
    }

    pub unsafe fn version_is_valid(data: *const StartupData) -> bool {
        rt::local!(version, [i8; SnapshotImpl::VERSION_STRING_LENGTH as usize]);
        rt::memset_inline(version as *mut rt::c_void, 0i32, SnapshotImpl::VERSION_STRING_LENGTH as usize);
        check_lt_2!(SnapshotImpl::VERSION_STRING_OFFSET + SnapshotImpl::VERSION_STRING_LENGTH, (*data).raw_size as u32, c"SnapshotImpl::kVersionStringOffset + SnapshotImpl::kVersionStringLength < static_cast<uint32_t>(data->raw_size)");
        Version::get_string(Vector::<i8>::with_data(version as *mut i8, SnapshotImpl::VERSION_STRING_LENGTH as usize));
        strncmp(
            version as *const i8,
            (*data).data.offset(SnapshotImpl::VERSION_STRING_OFFSET as isize),
            SnapshotImpl::VERSION_STRING_LENGTH as usize,
        ) == 0
    }

    // ---------------- Deserialization -----------------------------------------

    /// Initialize the Isolate from the internal snapshot. Returns false if no
    /// snapshot could be found.
    pub unsafe fn initialize(isolate: *mut Isolate) -> bool {
        if !Isolate::snapshot_available(isolate) {
            return false;
        }
        let blob = Isolate::snapshot_blob(isolate);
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
        Isolate::init_with_snapshot(
            isolate,
            startup_snapshot_data,
            read_only_snapshot_data,
            shared_heap_snapshot_data,
            Self::extract_rehashability(blob),
        )
    }

    /// Create a new context using the internal context snapshot.
    pub unsafe fn new_context_from_snapshot(
        isolate: *mut Isolate,
        global_proxy: DirectHandle<JSGlobalProxy>,
        context_index: usize,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        if !Isolate::snapshot_available(isolate) {
            return MaybeDirectHandle::from_direct_handle(DirectHandle::<Context>::new());
        }
        let blob = Isolate::snapshot_blob(isolate);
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

    pub unsafe fn clear_reconstructable_data_for_serialization(isolate: *mut Isolate, clear_recompilable_data: bool) {
        // Clear SFIs and JSRegExps.

        {
            let _scope = rt::scoped(HandleScope::new(isolate));
            rt::scoped!(VectorSharedFunctionInfoHandle, sfis_to_clear = VectorSharedFunctionInfoHandle::new());
            {
                rt::object!(
                    it = HeapObjectIterator::construct(Isolate::heap_mut(isolate), HeapObjectsFiltering::NoFiltering)
                );
                let mut o = HeapObjectIterator::next(it);
                while !o.is_null() {
                    'next: {
                        if clear_recompilable_data && is_shared_function_info_heap_object(o) {
                            let shared =
                                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(o);
                            if is_script_heap_object(SharedFunctionInfo::script(shared.arrow()))
                                && matches!(
                                    Script::type_(
                                        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(
                                            SharedFunctionInfo::script(shared.arrow())
                                        )
                                        .arrow()
                                    ),
                                    ScriptType::Extension
                                )
                            {
                                // Don't clear extensions, they cannot be recompiled.
                                break 'next;
                            }
                            if SharedFunctionInfo::can_discard_compiled(
                                shared.arrow(),
                                std::ptr::null_mut::<TaggedUnionInterpreterData>(),
                            ) {
                                VectorSharedFunctionInfoHandle::emplace_back::<
                                    Tagged<SharedFunctionInfo>,
                                    *mut Isolate,
                                    *mut Tagged<SharedFunctionInfo>,
                                    *mut *mut Isolate,
                                >(&raw mut sfis_to_clear, shared, isolate);
                            }
                        } else if is_js_regexp_heap_object(o) {
                            let regexp = cast::<TaggedHeapObject, Tagged<JSRegExp>, JSRegExp, HeapObject>(o);
                            if JSRegExp::has_data(regexp.arrow()) {
                                let data = JSRegExp::data(regexp.arrow(), IsolateForSandbox::new::<Isolate>(isolate));
                                if RegExpData::has_compiled_code(data.arrow()) {
                                    IrRegExpData::discard_compiled_code_for_serialization(
                                        trusted_cast::<
                                            Tagged<RegExpData>,
                                            Tagged<IrRegExpData>,
                                            IrRegExpData,
                                            RegExpData,
                                        >(data)
                                        .arrow(),
                                    );
                                }
                            }
                        }
                    }
                    o = HeapObjectIterator::next(it);
                }
            }
            // Clear the cached js-to-wasm wrappers.
            Heap::set_js_to_wasm_wrappers_2(
                Isolate::heap_mut(isolate),
                Heap::empty_protected_weak_fixed_array(Isolate::heap_mut(isolate)),
            );
            // Must happen after heap iteration since SFI::discard_compiled may allocate.
            let mut begin = VectorSharedFunctionInfoHandle::begin_mut(&raw mut sfis_to_clear);
            let end = VectorSharedFunctionInfoHandle::end_mut(&raw mut sfis_to_clear);
            while !eq_wrap_iter::<Handle<SharedFunctionInfo>>(begin, end) {
                let shared = DirectHandle::<SharedFunctionInfo>::from_handle(*begin.deref());
                if SharedFunctionInfo::can_discard_compiled(
                    shared.arrow().arrow().arrow(),
                    std::ptr::null_mut::<TaggedUnionInterpreterData>(),
                ) {
                    SharedFunctionInfo::discard_compiled(isolate, shared);
                }
                __wrap_iter::<*mut Handle<SharedFunctionInfo>>::inc(&raw mut begin);
            }
        }
        // Clear JSFunctions.
        {
            rt::object!(
                it = HeapObjectIterator::construct(Isolate::heap_mut(isolate), HeapObjectsFiltering::NoFiltering)
            );
            let mut o = HeapObjectIterator::next(it);
            while !o.is_null() {
                'next: {
                    if !is_js_function_heap_object(o) {
                        break 'next;
                    }
                    let fun = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(o);
                    JSFunction::complete_inobject_slack_tracking_if_active(fun.arrow(), isolate);
                    let shared = JSFunction::shared(fun.arrow());
                    if is_script_heap_object(SharedFunctionInfo::script(shared.arrow()))
                        && matches!(
                            Script::type_(
                                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(
                                    SharedFunctionInfo::script(shared.arrow())
                                )
                                .arrow()
                            ),
                            ScriptType::Extension
                        )
                    {
                        // Don't clear extensions, they cannot be recompiled.
                        break 'next;
                    }
                    // Also, clear out feedback vectors and recompilable code.
                    if JSFunction::can_discard_compiled(fun.arrow(), IsolateForSandbox::new::<Isolate>(isolate)) {
                        JSFunction::update_code(
                            fun.arrow(),
                            isolate,
                            Builtins::code_handle(Isolate::builtins(isolate), builtin::CompileLazy).deref(),
                            WriteBarrierMode::UPDATE_WRITE_BARRIER,
                        );
                    }
                    if !is_undefined(FeedbackCell::value(JSFunction::raw_feedback_cell(fun.arrow()).arrow()).base) {
                        FeedbackCell::set_value(JSFunction::raw_feedback_cell(fun.arrow()).arrow(), <TaggedUnion<Union3<Undefined, FeedbackVector, ClosureFeedbackCellArray>>>::from_tagged_read_only::<Undefined>(ReadOnlyRoots::from_isolate(isolate).undefined_value()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                    }
                }
                o = HeapObjectIterator::next(it);
            }
        }
        // PendingOptimizeTable also contains BytecodeArray, we need to clear the
        // recompilable code same as above.
        let roots = ReadOnlyRoots::from_isolate(isolate);
        Heap::set_functions_marked_for_manual_optimization_2(
            Isolate::heap_mut(isolate),
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        Heap::set_functions_marked_for_disabled_eager_inlining_2(
            Isolate::heap_mut(isolate),
            TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base),
        );
        {
            // Check if there are any asm.js / wasm functions on the heap.
            // These cannot be serialized due to restrictions with the js-to-wasm
            // wrapper. A tiered-up wrapper would have to be replaced with a generic
            // wrapper which isn't supported. For asm.js there also isn't any support
            // for the generic wrapper at all.
            rt::object!(
                it = HeapObjectIterator::construct(Isolate::heap_mut(isolate), HeapObjectsFiltering::FilterUnreachable)
            );
            let mut o = HeapObjectIterator::next(it);
            while !o.is_null() {
                if is_js_function_heap_object(o) {
                    let fun = cast::<TaggedHeapObject, Tagged<JSFunction>, JSFunction, HeapObject>(o);
                    if SharedFunctionInfo::has_wasm_exported_function_data(
                        JSFunction::shared(fun.arrow()).arrow(),
                        IsolateForSandbox::new::<Isolate>(isolate),
                    ) {
                        fatal!(c"Exported WebAssembly functions are not supported in snapshots");
                    }
                }
                o = HeapObjectIterator::next(it);
            }
        }
    }

    pub unsafe fn serialize_deserialize_and_verify_for_testing(
        isolate: *mut Isolate,
        default_context: DirectHandle<Context>,
    ) {
        rt::scoped!(UniquePtrArray_2<[i8; 0], *const i8>, auto_delete_serialized_data = UniquePtrArray_2::<[i8; 0], *const i8>::new());
        Heap::collect_all_available_garbage(Isolate::heap_mut(isolate), GarbageCollectionReason::SnapshotCreator);
        // Test serialization.
        let mut serialized_data: StartupData;
        {
            let safepoint_kind: SafepointKind =
                if Isolate::has_shared_space(isolate) { SafepointKind::Global } else { SafepointKind::Isolate };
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
            rt::scoped!(vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>, callbacks = vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::from_initializer_list(initializer_list::of(&[SerializeEmbedderFieldsCallback::new(SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()))])));
            serialized_data = Self::create(
                isolate,
                &raw mut contexts,
                &raw const callbacks,
                safepoint_scope,
                &raw const no_gc,
                flags,
            );
            UniquePtrArray_2::<[i8; 0], *const i8>::reset_with_ptr(
                &raw mut auto_delete_serialized_data,
                serialized_data.data,
            );
        }
        // The shared heap is verified on Heap teardown, which performs a global
        // safepoint. Both isolate and new_isolate are running in the same thread, so
        // park isolate before running new_isolate to avoid deadlock.
        LocalIsolate::execute_main_thread_while_parked::<SerializeDeserializeAndVerifyForTestingClosure>(
            Isolate::main_thread_local_isolate(isolate),
            SerializeDeserializeAndVerifyForTestingClosure { serialized_data: &raw mut serialized_data },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeDeserializeAndVerifyForTestingClosure {
    pub serialized_data: *mut StartupData,
}

impl SerializeDeserializeAndVerifyForTestingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // Test deserialization.
        let new_isolate = Isolate::make();
        rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, array_buffer_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
        {
            // Set serializer_enabled() to not install extensions and experimental
            // natives on the new isolate.
            // TODO(v8:10416): This should be a separate setting on the isolate.
            Isolate::enable_serializer(new_isolate);
            Isolate::enter(new_isolate);
            Isolate::set_snapshot_blob(new_isolate, (*this).serialized_data);
            Isolate::set_array_buffer_allocator(new_isolate, array_buffer_allocator.get());
            check!(Snapshot::initialize(new_isolate), c"Snapshot::Initialize(new_isolate)");
            let _scope = rt::scoped(HandleScope::new(new_isolate));
            let new_native_context = DirectHandle::<Context>::from_direct_handle_native_context(
                Bootstrapper::create_environment_for_testing(Isolate::bootstrapper(new_isolate)),
            );
            check!(
                is_native_context_heap_object(new_native_context.deref().base),
                c"IsNativeContext(*new_native_context)"
            );
        }
        Isolate::exit(new_isolate);
        Isolate::delete(new_isolate);
    }
}

rt::forward!(SerializeDeserializeAndVerifyForTestingClosure as Call: call(this: *const Self) = Self::call);

#[cfg(not(feature = "libv8.so"))]
impl Snapshot {
    /// Serializes the given isolate and contexts. Each context may have an
    /// associated callback to serialize internal fields. The default context must
    /// be passed at index 0.
    pub unsafe fn create(
        isolate: *mut Isolate,
        contexts: *mut VectorContextTagged,
        embedder_fields_serializers: *const vector<
            SerializeEmbedderFieldsCallback,
            allocator<SerializeEmbedderFieldsCallback>,
        >,
        safepoint_scope: *const SafepointScope,
        no_gc: *const DisallowGarbageCollection,
        mut flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC412.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC412.p(),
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
                c"V8.SnapshotCreate".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.SnapshotCreate".as_ptr(),
                h,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        Flags::<u32, u32, u32>::bitor_assign(&raw mut flags, Self::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS);
        let num_contexts = VectorContextTagged::size(contexts) as i32;
        let profile = V8_FLAGS.profile_deserialization.to_bool();
        let mut timer = ElapsedTimer::new();
        let mut ro_ms: f64 = 0.0;
        let mut startup_ms: f64 = 0.0;
        let mut shared_heap_ms: f64 = 0.0;
        rt::scoped!(vector<f64, allocator<f64>>, context_ms = vector::<f64, allocator<f64>>::with_n_and_x(num_contexts as usize, &0.0));
        if profile {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(read_only_serializer = ReadOnlySerializer::construct(isolate, flags));
        ReadOnlySerializer::serialize(read_only_serializer);
        if profile {
            ro_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        // TODO(v8:6593): generalize rehashing, and remove this flag.
        let mut can_be_rehashed = RootsSerializer::can_be_rehashed(read_only_serializer as *const RootsSerializer);
        rt::object!(shared_heap_serializer = SharedHeapSerializer::construct(isolate, flags));
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(startup_serializer = StartupSerializer::construct(isolate, flags, shared_heap_serializer));
        StartupSerializer::serialize_strong_references(startup_serializer, no_gc);
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        // Serialize each context with a new serializer.
        rt::scoped!(
            vector<*mut SnapshotData, allocator<*mut SnapshotData>>,
            context_snapshots = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::new()
        );
        vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::reserve(
            &raw mut context_snapshots,
            num_contexts as usize,
        );
        rt::scoped!(vector<i32, allocator<i32>>, context_allocation_sizes = vector::<i32, allocator<i32>>::new());
        for i in 0..num_contexts {
            if profile {
                ElapsedTimer::restart(&raw mut timer);
            }
            rt::object!(
                context_serializer = ContextSerializer::construct(
                    isolate,
                    flags,
                    startup_serializer,
                    *vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::index(
                        embedder_fields_serializers,
                        i as usize
                    )
                )
            );
            ContextSerializer::serialize(context_serializer, VectorContextTagged::at_mut(contexts, i as usize), no_gc);
            can_be_rehashed = can_be_rehashed && ContextSerializer::can_be_rehashed(context_serializer);
            let p = rt::operator_new(size_of::<SnapshotData>()) as *mut SnapshotData;
            SnapshotData::construct(p, context_serializer as *const Serializer);
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::push_back_move(&raw mut context_snapshots, p);
            if profile {
                *vector::<f64, allocator<f64>>::index_mut(&raw mut context_ms, i as usize) =
                    TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            }
            if V8_FLAGS.serialization_statistics.to_bool() {
                vector::<i32, allocator<i32>>::push_back_move(
                    &raw mut context_allocation_sizes,
                    Serializer::total_allocation_size(context_serializer as *const Serializer),
                );
            }
        }
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        StartupSerializer::serialize_weak_references_and_deferred(startup_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(startup_serializer as *const RootsSerializer);
        StartupSerializer::check_no_dirty_finalization_registries(startup_serializer);
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        SharedHeapSerializer::finalize_serialization(shared_heap_serializer);
        can_be_rehashed =
            can_be_rehashed && RootsSerializer::can_be_rehashed(shared_heap_serializer as *const RootsSerializer);
        if profile {
            shared_heap_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
        }
        if V8_FLAGS.serialization_statistics.to_bool() {
            // The shared heap snapshot can be empty, no problem.
            // DCHECK_NE(shared_heap_serializer.total_allocation_size(), 0);
            let mut per_isolate_allocation_size =
                Serializer::total_allocation_size(startup_serializer as *const Serializer);
            let per_process_allocation_size =
                Serializer::total_allocation_size(read_only_serializer as *const Serializer);
            // TODO(jgruber): At snapshot-generation time we don't know whether the
            // shared heap snapshot will actually be shared at runtime, or if it will
            // be deserialized into each isolate. Conservatively account to per-isolate
            // memory here.
            per_isolate_allocation_size = per_isolate_allocation_size
                .wrapping_add(Serializer::total_allocation_size(shared_heap_serializer as *const Serializer));
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"Deserialization will allocate:\n".as_ptr(), rt::va!());
            print_f(c"%10d bytes per process\n".as_ptr(), rt::va!(per_process_allocation_size));
            print_f(c"%10d bytes per isolate\n".as_ptr(), rt::va!(per_isolate_allocation_size));
            for i in 0..num_contexts {
                print_f(
                    c"%10d bytes per context #%d\n".as_ptr(),
                    rt::va!(
                        *vector::<i32, allocator<i32>>::index_mut(&raw mut context_allocation_sizes, i as usize),
                        i
                    ),
                );
            }
            print_f(c"\n".as_ptr(), rt::va!());
        }
        if profile {
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(read_only_snapshot = SnapshotData::construct(read_only_serializer as *const Serializer));
        if profile {
            ro_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(shared_heap_snapshot = SnapshotData::construct(shared_heap_serializer as *const Serializer));
        if profile {
            shared_heap_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            ElapsedTimer::restart(&raw mut timer);
        }
        rt::object!(startup_snapshot = SnapshotData::construct(startup_serializer as *const Serializer));
        if profile {
            startup_ms += TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(
                c"[Serializing read-only space (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(read_only_snapshot).length(), ro_ms),
            );
            print_f(
                c"[Serializing isolate (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(startup_snapshot).length(), startup_ms),
            );
            print_f(
                c"[Serializing shared heap (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(SnapshotData::raw_data(shared_heap_snapshot).length(), shared_heap_ms),
            );
            for i in 0..num_contexts {
                print_f(
                    c"[Serializing context #%d (%d bytes) took %0.3f ms]\n".as_ptr(),
                    rt::va!(
                        i,
                        SnapshotData::raw_data(*vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::index_mut(
                            &raw mut context_snapshots,
                            i as usize
                        ))
                        .length(),
                        *vector::<f64, allocator<f64>>::index_mut(&raw mut context_ms, i as usize)
                    ),
                );
            }
        }
        let result = SnapshotImpl::create_snapshot_blob(
            startup_snapshot,
            read_only_snapshot,
            shared_heap_snapshot,
            &raw const context_snapshots,
            can_be_rehashed,
        );
        let mut begin =
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::begin_mut(&raw mut context_snapshots);
        let end = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::end_mut(&raw mut context_snapshots);
        while !eq_wrap_iter::<*mut SnapshotData>(begin, end) {
            let ptr = *begin.deref() as *const SnapshotData;
            if !(ptr as *mut SnapshotData).is_null() {
                SnapshotData::delete(ptr as *mut SnapshotData);
            }
            __wrap_iter::<*mut *mut SnapshotData>::inc(&raw mut begin);
        }
        check!(Self::verify_checksum(&raw const result), c"Snapshot::VerifyChecksum(&result)");
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC412: rt::Global<isize> = rt::Global::new(0);

#[cfg(not(feature = "libv8.so"))]
impl SnapshotImpl {
    pub unsafe fn create_snapshot_blob(
        startup_snapshot_in: *const SnapshotData,
        read_only_snapshot_in: *const SnapshotData,
        shared_heap_snapshot_in: *const SnapshotData,
        context_snapshots_in: *const vector<*mut SnapshotData, allocator<*mut SnapshotData>>,
        can_be_rehashed: bool,
    ) -> StartupData {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC538.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC538.p(),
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
                c"V8.SnapshotCompress".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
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
        let num_contexts = vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::size(context_snapshots) as u32;
        let read_only_offset = Self::read_only_snapshot_offset(num_contexts as i32);
        let mut total_length = read_only_offset as usize;
        total_length = total_length.wrapping_add(SnapshotData::raw_data(read_only_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::raw_data(startup_snapshot).length() as usize);
        total_length = total_length.wrapping_add(SnapshotData::raw_data(shared_heap_snapshot).length() as usize);
        for context_snapshot in rt::values(
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::begin(context_snapshots).__i,
            vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::end(context_snapshots).__i,
        ) {
            total_length = total_length.wrapping_add(SnapshotData::raw_data(context_snapshot).length() as usize);
        }
        let total_length_int = checked_cast_i32_usize(total_length);
        let data = rt::operator_new_array(rt::array_size::<i8>(total_length_int as usize, 0)) as *mut i8;
        // Zero out pre-payload data. Part of that is only used for padding.
        rt::memset(data as *mut rt::c_void, 0i32, read_only_offset as usize);
        Self::set_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET, num_contexts);
        Self::set_header_value(data, Self::REHASHABILITY_OFFSET, if can_be_rehashed { 1i32 } else { 0i32 } as u32);
        // Write version string into snapshot data.
        rt::memset_inline(
            data.offset(Self::VERSION_STRING_OFFSET as isize) as *mut rt::c_void,
            0i32,
            Self::VERSION_STRING_LENGTH as usize,
        );
        Version::get_string(Vector::<i8>::with_data(
            data.offset(Self::VERSION_STRING_OFFSET as isize),
            Self::VERSION_STRING_LENGTH as usize,
        ));
        let mut payload_offset = read_only_offset;
        // Read-only snapshot first, so it's close to the start of the blob.
        // When the blob is page-aligned in the executable, this allows the
        // RO space image within it to also be page-aligned.
        let mut payload_length = SnapshotData::raw_data(read_only_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(read_only_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        Self::set_header_value(
            data,
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            checksum(vector_of_with_size::<*const u8, ConstVector<u8>>(
                data.offset(payload_offset as isize) as *const u8,
                payload_length as usize,
            )),
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"Snapshot blob consists of:\n".as_ptr(), rt::va!());
            print_f(c"%10d bytes for read-only\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Startup snapshot (isolate-specific data).
        Self::set_header_value(data, Self::STARTUP_OFFSET_OFFSET, payload_offset);
        payload_length = SnapshotData::raw_data(startup_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(startup_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            print_f(c"%10d bytes for startup\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Shared heap.
        Self::set_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET, payload_offset);
        payload_length = SnapshotData::raw_data(shared_heap_snapshot).length() as u32;
        copy_bytes::<i8>(
            data.offset(payload_offset as isize),
            SnapshotData::raw_data(shared_heap_snapshot).begin() as *const i8,
            payload_length as usize,
        );
        if V8_FLAGS.serialization_statistics.to_bool() {
            // These prints must match the regexp in test/memory/Memory.json
            print_f(c"%10d bytes for shared heap\n".as_ptr(), rt::va!(payload_length));
        }
        payload_offset = payload_offset.wrapping_add(payload_length);
        // Context snapshots (context-specific data).
        for i in 0..num_contexts {
            Self::set_header_value(data, Self::context_snapshot_offset_offset(i as i32), payload_offset);
            let context_snapshot =
                *vector::<*mut SnapshotData, allocator<*mut SnapshotData>>::index(context_snapshots, i as usize);
            payload_length = SnapshotData::raw_data(context_snapshot).length() as u32;
            copy_bytes::<i8>(
                data.offset(payload_offset as isize),
                SnapshotData::raw_data(context_snapshot).begin() as *const i8,
                payload_length as usize,
            );
            if V8_FLAGS.serialization_statistics.to_bool() {
                // These prints must match the regexp in test/memory/Memory.json
                print_f(c"%10d bytes for context #%d\n".as_ptr(), rt::va!(payload_length, i));
            }
            payload_offset = payload_offset.wrapping_add(payload_length);
        }
        if V8_FLAGS.serialization_statistics.to_bool() {
            print_f(c"\n".as_ptr(), rt::va!());
        }
        let result = StartupData { data: data, raw_size: total_length_int };
        Self::set_header_value(data, Self::CHECKSUM_OFFSET, checksum(Self::checksummed_content(&raw const result)));
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC538: rt::Global<isize> = rt::Global::new(0);

impl SnapshotImpl {
    pub unsafe fn extract_num_contexts(data: *const StartupData) -> u32 {
        Self::get_header_value(data, Self::NUMBER_OF_CONTEXTS_OFFSET)
    }
}

impl Snapshot {
    pub unsafe fn get_expected_checksum(data: *const StartupData) -> u32 {
        SnapshotImpl::get_header_value(data, SnapshotImpl::CHECKSUM_OFFSET)
    }

    pub unsafe fn calculate_checksum(data: *const StartupData) -> u32 {
        checksum(SnapshotImpl::checksummed_content(data))
    }

    pub unsafe fn verify_checksum(data: *const StartupData) -> bool {
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        let expected = Self::get_expected_checksum(data);
        let result = Self::calculate_checksum(data);
        if V8_FLAGS.profile_deserialization.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(c"[Verifying snapshot checksum took %0.3f ms]\n".as_ptr(), rt::va!(ms));
        }
        result == expected
    }
}

impl SnapshotImpl {
    pub unsafe fn extract_context_offset(data: *const StartupData, index: u32) -> u32 {
        // Extract the offset of the context at a given index from the StartupData,
        // and check that it is within bounds.
        let context_offset = Self::get_header_value(data, Self::context_snapshot_offset_offset(index as i32));
        check_lt_2!(context_offset, (*data).raw_size as u32, c"context_offset < static_cast<uint32_t>(data->raw_size)");
        context_offset
    }
}

impl Snapshot {
    pub unsafe fn extract_rehashability(data: *const StartupData) -> bool {
        let rehashability = SnapshotImpl::get_header_value(data, SnapshotImpl::REHASHABILITY_OFFSET);
        check_implies!(rehashability != 0, rehashability == 1, c"rehashability != 0 implies rehashability == 1");
        rehashability != 0
    }

    pub unsafe fn extract_read_only_snapshot_checksum(data: *const StartupData) -> u32 {
        SnapshotImpl::get_header_value(data, SnapshotImpl::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET)
    }
}

pub unsafe fn extract_data(snapshot: *const StartupData, start_offset: u32, end_offset: u32) -> ConstVector<u8> {
    check_lt_2!(start_offset, end_offset, c"start_offset < end_offset");
    let _cmp = cmp_lt_impl_lhs::<u32>(end_offset, (*snapshot).raw_size);
    rt::check!(_cmp, v8_fatal, c"end_offset < snapshot->raw_size");
    let length = end_offset.wrapping_sub(start_offset);
    let data = (*snapshot).data.offset(start_offset as isize) as *const u8;
    ConstVector::with_data(data, length as usize)
}

impl SnapshotImpl {
    pub unsafe fn extract_startup_data(data: *const StartupData) -> ConstVector<u8> {
        extract_data(
            data,
            Self::get_header_value(data, Self::STARTUP_OFFSET_OFFSET),
            Self::get_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET),
        )
    }

    pub unsafe fn extract_read_only_data(data: *const StartupData) -> ConstVector<u8> {
        let num_contexts = Self::extract_num_contexts(data);
        extract_data(
            data,
            Self::read_only_snapshot_offset(num_contexts as i32),
            Self::get_header_value(data, Self::STARTUP_OFFSET_OFFSET),
        )
    }

    pub unsafe fn extract_shared_heap_data(data: *const StartupData) -> ConstVector<u8> {
        extract_data(
            data,
            Self::get_header_value(data, Self::SHARED_HEAP_OFFSET_OFFSET),
            Self::get_header_value(data, Self::context_snapshot_offset_offset(0)),
        )
    }

    pub unsafe fn extract_context_data(data: *const StartupData, index: u32) -> ConstVector<u8> {
        let num_contexts = Self::extract_num_contexts(data);
        check_lt_2!(index, num_contexts, c"index < num_contexts");
        let context_offset = Self::extract_context_offset(data, index);
        let next_context_offset: u32;
        if index == num_contexts.wrapping_sub(1) {
            next_context_offset = (*data).raw_size as u32;
        } else {
            next_context_offset = Self::extract_context_offset(data, index.wrapping_add(1));
            let _cmp = cmp_lt_impl_lhs::<u32>(next_context_offset, (*data).raw_size);
            rt::check!(_cmp, v8_fatal, c"next_context_offset < data->raw_size");
        }
        let context_data = (*data).data.offset(context_offset as isize) as *const u8;
        let context_length = next_context_offset.wrapping_sub(context_offset);
        ConstVector::with_data(context_data, context_length as usize)
    }

    pub unsafe fn check_version(data: *const StartupData) {
        if !Snapshot::version_is_valid(data) {
            rt::local!(version, [i8; Self::VERSION_STRING_LENGTH as usize]);
            rt::memset_inline(version as *mut rt::c_void, 0i32, Self::VERSION_STRING_LENGTH as usize);
            check_lt_2!(
                Self::VERSION_STRING_OFFSET + Self::VERSION_STRING_LENGTH,
                (*data).raw_size as u32,
                c"kVersionStringOffset + kVersionStringLength < static_cast<uint32_t>(data->raw_size)"
            );
            Version::get_string(Vector::<i8>::with_data(version as *mut i8, Self::VERSION_STRING_LENGTH as usize));
            v8_fatal(c"Version mismatch between V8 binary and snapshot.\n#   V8 binary version: %.*s\n#    Snapshot version: %.*s\n# The snapshot consists of %d bytes and contains %d context(s).".as_ptr(), rt::va!(Self::VERSION_STRING_LENGTH, version as *mut i8, Self::VERSION_STRING_LENGTH, (*data).data.offset(Self::VERSION_STRING_OFFSET as isize), (*data).raw_size, Self::extract_num_contexts(data)));
        }
    }
}

pub unsafe fn run_extra_code(
    isolate: *mut v8_isolate::Isolate,
    context: Local<v8_context::Context>,
    utf8_source: *const i8,
    name: *const i8,
) -> bool {
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(try_catch = TryCatch::construct(isolate));
    let mut source_string = Local::<String>::new();
    if !MaybeLocal::<String>::to_local(
        &String::new_from_utf8(isolate, utf8_source, NewStringType::Normal, -1),
        &raw mut source_string,
    ) {
        return false;
    }
    let resource_name =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1));
    rt::local!(
        origin = ScriptOrigin::construct(
            Local::<Value>::from_local(resource_name),
            0,
            0,
            false,
            -1,
            Local::<Value>::new(),
            false,
            false,
            false,
            Local::<Data>::new()
        )
    );
    rt::scoped!(
        ScriptCompilerSource,
        source = ScriptCompilerSource::with_origin(
            source_string,
            origin,
            std::ptr::null_mut::<CachedData>(),
            std::ptr::null_mut::<ConsumeCodeCacheTask>()
        )
    );
    let mut script = Local::<v8_script::Script>::new();
    if !MaybeLocal::<v8_script::Script>::to_local(
        &ScriptCompiler::compile(
            context,
            &raw mut source,
            ScriptCompiler::NO_COMPILE_OPTIONS,
            NoCacheReason::NoCacheNoReason,
        ),
        &raw mut script,
    ) {
        return false;
    }
    if v8_script::Script::run(Local::<v8_script::Script>::arrow(&raw const script), context).is_empty() {
        return false;
    }
    check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
    true
}

pub unsafe fn create_snapshot_data_blob_internal_snapshot_creator(
    function_code_handling: FunctionCodeHandling,
    embedded_source: *const i8,
    snapshot_creator: *mut SnapshotCreator,
    serializer_flags: Flags<u32, u32, u32>,
) -> StartupData {
    let creator = SnapshotCreatorImpl::from_snapshot_creator(snapshot_creator);
    {
        let v8_isolate = SnapshotCreatorImpl::isolate(creator) as *mut v8_isolate::Isolate;
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(v8_isolate));
        let context = v8_context::Context::make(
            v8_isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if !embedded_source.is_null() && !run_extra_code(v8_isolate, context, embedded_source, c"<embedded>".as_ptr()) {
            return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
        }
        SnapshotCreatorImpl::set_default_context(
            creator,
            Utils::open_direct_handle_context(Local::<v8_context::Context>::deref(&raw const context)),
            SerializeEmbedderFieldsCallback::new(
                SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
    }
    SnapshotCreatorImpl::create_blob(creator, function_code_handling, serializer_flags)
}

pub unsafe fn create_snapshot_data_blob_internal(
    function_code_handling: FunctionCodeHandling,
    embedded_source: *const i8,
    serializer_flags: Flags<u32, u32, u32>,
) -> StartupData {
    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, array_buffer_allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = array_buffer_allocator.get();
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
    embedded_source: *const i8,
) -> StartupData {
    create_snapshot_data_blob_internal(function_code_handling, embedded_source, Snapshot::DEFAULT_SERIALIZER_FLAGS)
}

pub unsafe fn warm_up_snapshot_data_blob_internal(
    cold_snapshot_blob: StartupData,
    warmup_source: *const i8,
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

    rt::scoped!(unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>, allocator = unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(ArrayBufferAllocator::new_default_allocator()));
    rt::object!(params = CreateParams::construct());
    (*params).snapshot_blob = &raw const cold_snapshot_blob;
    (*params).array_buffer_allocator = allocator.get();
    rt::object!(snapshot_creator = SnapshotCreator::construct(params));
    let isolate = SnapshotCreator::get_isolate(snapshot_creator);
    {
        let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        let context = v8_context::Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        if !run_extra_code(isolate, context, warmup_source, c"<warm-up>".as_ptr()) {
            return StartupData { data: std::ptr::null::<i8>(), raw_size: 0 };
        }
    }
    {
        let _handle_scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
        v8_isolate::Isolate::context_disposed_notification_context_dependants(isolate, ContextDependants::NoDependants);
        let context = v8_context::Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        SnapshotCreator::set_default_context(
            snapshot_creator,
            context,
            SerializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            SerializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            SerializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
    }
    SnapshotCreator::create_blob(snapshot_creator, FunctionCodeHandling::Keep)
}

impl SnapshotCreatorImpl {
    pub unsafe fn init_internal(this: *mut Self, blob: *const StartupData) {
        Isolate::enable_serializer((*this).isolate);
        Isolate::enter((*this).isolate);
        if !blob.is_null() && (*blob).raw_size > 0 {
            Isolate::set_snapshot_blob((*this).isolate, blob);
            Snapshot::initialize((*this).isolate);
        } else {
            Isolate::init_without_snapshot((*this).isolate);
        }
        BaselineBatchCompiler::set_enabled(Isolate::baseline_batch_compiler((*this).isolate), false);
        // Reserve a spot for the default context s.t. the call sequence of
        // set_default_context / add_context remains independent.
        vector::<SerializableContext, allocator<SerializableContext>>::push_back_move_4(
            &raw mut (*this).contexts,
            &mut SerializableContext::new(),
        );
    }

    /// This ctor is used for internal usages:
    /// 1. %ProfileCreateSnapshotDataBlob(): Needs to hook into an existing
    ///    Isolate.
    ///
    /// TODO(v8:14490): Refactor 1. to go through the public API and simplify this
    /// part of the internal snapshot creator.
    pub unsafe fn construct_with_isolate_and_api_external_references(
        this: *mut Self,
        isolate: *mut Isolate,
        api_external_references: *const isize,
        existing_blob: *const StartupData,
        owns_isolate: bool,
    ) {
        (*this).owns_isolate = owns_isolate;
        (*this).isolate = if isolate.is_null() { Isolate::make() } else { isolate };
        (*this).array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(
                ArrayBufferAllocator::new_default_allocator(),
            );
        (*this).contexts = vector::<SerializableContext, allocator<SerializableContext>>::new();
        Isolate::set_array_buffer_allocator((*this).isolate, (*this).array_buffer_allocator.get());
        Isolate::set_api_external_references((*this).isolate, api_external_references);
        Self::init_internal(
            this,
            if !existing_blob.is_null() { existing_blob } else { Snapshot::default_snapshot_blob() },
        );
    }

    pub unsafe fn construct(this: *mut Self, params: *const CreateParams) {
        Self::construct_with_isolate_and_owns_isolate(this, Isolate::make(), true, params);
    }

    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, params: *const CreateParams) {
        Self::construct_with_isolate_and_owns_isolate(this, isolate, false, params);
    }

    pub unsafe fn construct_with_isolate_and_owns_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        owns_isolate: bool,
        params: *const CreateParams,
    ) {
        (*this).owns_isolate = owns_isolate;
        (*this).isolate = isolate;
        (*this).array_buffer_allocator =
            unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::new();
        (*this).contexts = vector::<SerializableContext, allocator<SerializableContext>>::new();
        {
            rt::scoped!(
                shared_ptr<ArrayBufferAllocator>,
                allocator = <shared_ptr<ArrayBufferAllocator>>::new_copy((*params).array_buffer_allocator_shared)
            );
            if allocator.to_bool() {
                check!(
                    (*params).array_buffer_allocator.is_null() || (*params).array_buffer_allocator == allocator.get(),
                    c"params.array_buffer_allocator == nullptr || params.array_buffer_allocator == allocator.get()"
                );
                Isolate::set_array_buffer_allocator((*this).isolate, allocator.get());
                Isolate::set_array_buffer_allocator_shared(
                    (*this).isolate,
                    <shared_ptr<ArrayBufferAllocator>>::new_move(&raw mut allocator),
                );
            } else {
                check_not_null!((*params).array_buffer_allocator, c"(params.array_buffer_allocator) != nullptr");
                Isolate::set_array_buffer_allocator((*this).isolate, (*params).array_buffer_allocator);
            }
        }
        Isolate::set_api_external_references((*this).isolate, (*params).external_references);
        let mut cpp_heap = (*params).cpp_heap;
        if cpp_heap.is_null() {
            cpp_heap = unique_ptr::<CppHeap, default_delete<CppHeap>>::release(
                &mut rt::scoped(CppHeap::create(
                    V8::get_current_platform(),
                    &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
                ))
                .0,
            );
        }
        Heap::configure_heap(Isolate::heap_mut((*this).isolate), &raw const (*params).constraints, cpp_heap);
        Self::init_internal(
            this,
            if !(*params).snapshot_blob.is_null() {
                (*params).snapshot_blob
            } else {
                Snapshot::default_snapshot_blob()
            },
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn destroy(this: *mut Self) {
        if ReadOnlySpace::writable(Heap::read_only_space(Isolate::heap_mut((*this).isolate))) {
            // Finalize the RO heap in order to leave the Isolate in a consistent state.
            ReadOnlyHeap::on_create_heap_objects_complete(Isolate::read_only_heap((*this).isolate), (*this).isolate);
        }
        // Destroy leftover global handles (i.e. if create_blob was never called).
        let mut i: usize = 0;
        while i < vector::<SerializableContext, allocator<SerializableContext>>::size(&raw const (*this).contexts) {
            GlobalHandles::destroy_with_location(
                (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                    &raw mut (*this).contexts,
                    i,
                ))
                .handle_location,
            );
            (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(&raw mut (*this).contexts, i))
                .handle_location = std::ptr::null_mut::<usize>();
            i += 1;
        }
        Isolate::exit((*this).isolate);
        if (*this).owns_isolate {
            Isolate::delete((*this).isolate);
        }
        vector::<SerializableContext, allocator<SerializableContext>>::destroy(&raw mut (*this).contexts);
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).array_buffer_allocator,
        );
    }

    pub unsafe fn set_default_context(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        callback: SerializeEmbedderFieldsCallback,
    ) {
        check!(
            Heap::contains(Isolate::heap_mut((*this).isolate), context.deref().base),
            c"isolate_->heap()->Contains(*context)"
        );
        (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
            &raw mut (*this).contexts,
            Self::DEFAULT_CONTEXT_INDEX,
        ))
        .handle_location =
            GlobalHandles::create::<NativeContext>(Isolate::global_handles((*this).isolate), context.deref())
                .base
                .location();
        (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
            &raw mut (*this).contexts,
            Self::DEFAULT_CONTEXT_INDEX,
        ))
        .callback = callback;
    }

    pub unsafe fn add_context(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        mut callback: SerializeEmbedderFieldsCallback,
    ) -> usize {
        check!(
            Heap::contains(Isolate::heap_mut((*this).isolate), context.deref().base),
            c"isolate_->heap()->Contains(*context)"
        );
        let index = vector::<SerializableContext, allocator<SerializableContext>>::size(&raw const (*this).contexts)
            .wrapping_sub(Self::FIRST_ADDTL_CONTEXT_INDEX);
        vector::<SerializableContext, allocator<SerializableContext>>::emplace_back::<
            *mut usize,
            *mut SerializeEmbedderFieldsCallback,
            *mut usize,
            *mut SerializeEmbedderFieldsCallback,
        >(
            &raw mut (*this).contexts,
            GlobalHandles::create::<NativeContext>(Isolate::global_handles((*this).isolate), context.deref())
                .base
                .location(),
            &raw mut callback,
        );
        index
    }

    pub unsafe fn add_data_native_context(
        this: *mut Self,
        context: DirectHandle<NativeContext>,
        object: usize,
    ) -> usize {
        check!(
            Heap::contains(Isolate::heap_mut((*this).isolate), context.deref().base),
            c"isolate_->heap()->Contains(*context)"
        );
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let obj = DirectHandle::<Object>::with_object_object(TaggedObject::with_o(object), (*this).isolate);
        let mut list: DirectHandle<ArrayList> =
            if !is_array_list(Context::serialized_objects(context.arrow().arrow().arrow() as *const Context)) {
                ArrayList::make_isolate((*this).isolate, 1, AllocationType::Young)
            } else {
                direct_handle_tagged::<Tagged<ArrayList>, ArrayList>(
                    cast::<TaggedHeapObject, Tagged<ArrayList>, ArrayList, HeapObject>(Context::serialized_objects(
                        context.arrow().arrow().arrow() as *const Context,
                    )),
                    (*this).isolate,
                )
            };
        let index = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow().arrow())) as usize;
        list = ArrayList::add_object((*this).isolate, list, obj, AllocationType::Young);
        Context::set_serialized_objects(context.arrow().arrow().arrow() as *mut Context, list.deref().base);
        index
    }

    pub unsafe fn add_data(this: *mut Self, object: usize) -> usize {
        let _scope = rt::scoped(HandleScope::new((*this).isolate));
        let obj = DirectHandle::<Object>::with_object_object(TaggedObject::with_o(object), (*this).isolate);
        let mut list: DirectHandle<ArrayList> =
            if !is_array_list(Heap::serialized_objects(Isolate::heap_mut((*this).isolate))) {
                ArrayList::make_isolate((*this).isolate, 1, AllocationType::Young)
            } else {
                direct_handle_tagged::<Tagged<ArrayList>, ArrayList>(
                    cast::<TaggedHeapObject, Tagged<ArrayList>, ArrayList, HeapObject>(Heap::serialized_objects(
                        Isolate::heap_mut((*this).isolate),
                    )),
                    (*this).isolate,
                )
            };
        let index = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow().arrow())) as usize;
        list = ArrayList::add_object((*this).isolate, list, obj, AllocationType::Young);
        Heap::set_serialized_objects_2(Isolate::heap_mut((*this).isolate), list.deref().base);
        index
    }

    pub unsafe fn context_at(this: *const Self, i: usize) -> DirectHandle<NativeContext> {
        DirectHandle::from_slot(
            (*vector::<SerializableContext, allocator<SerializableContext>>::index(&raw const (*this).contexts, i))
                .handle_location,
        )
    }
}

pub unsafe fn convert_serialized_objects_to_fixed_array(isolate: *mut Isolate) {
    if !is_array_list(Heap::serialized_objects(Isolate::heap_mut(isolate))) {
        Heap::set_serialized_objects_2(
            Isolate::heap_mut(isolate),
            ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base,
        );
    } else {
        let list = DirectHandle::<ArrayList>::with_object(
            cast::<TaggedHeapObject, Tagged<ArrayList>, ArrayList, HeapObject>(Heap::serialized_objects(
                Isolate::heap_mut(isolate),
            )),
            isolate,
        );
        let elements = ArrayList::to_fixed_array(isolate, list, AllocationType::Young);
        Heap::set_serialized_objects_2(Isolate::heap_mut(isolate), elements.deref().base);
    }
}

pub unsafe fn convert_serialized_objects_to_fixed_array_with_context(
    isolate: *mut Isolate,
    context: DirectHandle<NativeContext>,
) {
    if !is_array_list(Context::serialized_objects(context.arrow().arrow().arrow() as *const Context)) {
        Context::set_serialized_objects(
            context.arrow().arrow().arrow() as *mut Context,
            ReadOnlyRoots::from_isolate(isolate).empty_fixed_array().base.base,
        );
    } else {
        let list = DirectHandle::<ArrayList>::with_object(
            cast::<TaggedHeapObject, Tagged<ArrayList>, ArrayList, HeapObject>(Context::serialized_objects(
                context.arrow().arrow().arrow() as *const Context,
            )),
            isolate,
        );
        let elements = ArrayList::to_fixed_array(isolate, list, AllocationType::Young);
        Context::set_serialized_objects(context.arrow().arrow().arrow() as *mut Context, elements.deref().base);
    }
}

impl SnapshotCreatorImpl {
    pub unsafe fn create_blob(
        this: *mut Self,
        function_code_handling: FunctionCodeHandling,
        serializer_flags: Flags<u32, u32, u32>,
    ) -> StartupData {
        check!(!Self::created(this), c"!created()");
        check!(
            !(*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                &raw mut (*this).contexts,
                Self::DEFAULT_CONTEXT_INDEX
            ))
            .handle_location
            .is_null(),
            c"contexts_[kDefaultContextIndex].handle_location != nullptr"
        );
        let num_contexts =
            vector::<SerializableContext, allocator<SerializableContext>>::size(&raw const (*this).contexts);
        let num_additional_contexts = num_contexts.wrapping_sub(1);
        // Create and store lists of embedder-provided data needed during
        // serialization.
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            // Convert list of context-independent data to FixedArray.
            convert_serialized_objects_to_fixed_array((*this).isolate);
            // Convert lists of context-dependent data to FixedArray.
            for i in 0..num_contexts {
                convert_serialized_objects_to_fixed_array_with_context((*this).isolate, Self::context_at(this, i));
            }
            // We need to store the global proxy size upfront in case we need the
            // bootstrapper to create a global proxy before we deserialize the context.
            let global_proxy_sizes = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                num_additional_contexts as u32,
                AllocationType::Old,
                AllocationHint::new(),
            ));
            for i in Self::FIRST_ADDTL_CONTEXT_INDEX..num_contexts {
                <TaggedArrayBase<FixedArray, Object>>::set(
                    global_proxy_sizes.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    (i - Self::FIRST_ADDTL_CONTEXT_INDEX) as u32,
                    Smi::from_int(HeapObject::size(
                        NativeContext::global_proxy(Self::context_at(this, i).arrow().arrow().arrow()).arrow()
                            as *const HeapObject,
                    )),
                );
            }
            Heap::set_serialized_global_proxy_sizes_2(Isolate::heap_mut((*this).isolate), global_proxy_sizes.deref());
        }
        // We might rehash strings and re-sort descriptors. Clear the lookup cache.
        DescriptorLookupCache::clear(Isolate::descriptor_lookup_cache((*this).isolate));
        // If we don't do this then we end up with a stray root pointing at the
        // context even after we have disposed of the context.
        {
            // Note that we need to run a garbage collection without stack at this
            // point, so that all dead objects are reclaimed. This is required to avoid
            // conservative stack scanning and guarantee deterministic behaviour.
            rt::object!(
                stack_scope = EmbedderStackStateScope::construct(
                    Isolate::heap_mut((*this).isolate),
                    EmbedderStackStateOrigin::ExplicitInvocation,
                    EmbedderStackState::NoHeapPointers
                )
            );
            Heap::collect_all_available_garbage(
                Isolate::heap_mut((*this).isolate),
                GarbageCollectionReason::SnapshotCreator,
            );
        }
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            Heap::compact_weak_array_lists(Isolate::heap_mut((*this).isolate));
        }
        Snapshot::clear_reconstructable_data_for_serialization(
            (*this).isolate,
            matches!(function_code_handling, FunctionCodeHandling::Clear),
        );
        let safepoint_kind: SafepointKind =
            if Isolate::has_shared_space((*this).isolate) { SafepointKind::Global } else { SafepointKind::Isolate };
        rt::object!(safepoint_scope = SafepointScope::construct((*this).isolate, safepoint_kind));
        let no_gc_from_here_on = DisallowGarbageCollection::new();
        // RO space is usually writable when serializing a snapshot s.t. preceding
        // heap initialization can also extend RO space. There are notable exceptions
        // though, including --stress-snapshot and serializer cctests.
        if ReadOnlySpace::writable(Heap::read_only_space(Isolate::heap_mut((*this).isolate))) {
            // Promote objects from mutable heap spaces to read-only space prior to
            // serialization. Objects can be promoted if a) they are themselves
            // immutable-after-deserialization and b) all objects in the transitive
            // object graph also satisfy condition a).
            ReadOnlyPromotion::promote((*this).isolate, safepoint_scope, &raw const no_gc_from_here_on);
            // When creating the snapshot from scratch, we are responsible for sealing
            // the RO heap here. Note we cannot delegate the responsibility e.g. to
            // Isolate::Init since it should still be possible to allocate into RO
            // space after the Isolate has been initialized, for example as part of
            // Context creation.
            ReadOnlyHeap::on_create_heap_objects_complete(Isolate::read_only_heap((*this).isolate), (*this).isolate);
        }
        // Create a vector with all contexts and destroy associated global handles.
        // This is important because serialization visits active global handles as
        // roots, which we don't want for our internal SnapshotCreatorImpl-related
        // data.
        // Note these contexts may be dead after calling Clear(), but will not be
        // collected until serialization completes and the DisallowGarbageCollection
        // scope above goes out of scope.
        rt::scoped!(VectorContextTagged, raw_contexts = VectorContextTagged::new());
        VectorContextTagged::reserve(&raw mut raw_contexts, num_contexts);
        {
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            for i in 0..num_contexts {
                VectorContextTagged::push_back_move(
                    &raw mut raw_contexts,
                    <Tagged<Context>>::from_tagged::<NativeContext>(Self::context_at(this, i).deref()),
                );
                GlobalHandles::destroy_with_location(
                    (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                        &raw mut (*this).contexts,
                        i,
                    ))
                    .handle_location,
                );
                (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                    &raw mut (*this).contexts,
                    i,
                ))
                .handle_location = std::ptr::null_mut::<usize>();
            }
        }
        // Check that values referenced by global/eternal handles are accounted for.
        rt::object!(handle_checker = SerializedHandleChecker::construct((*this).isolate, &raw mut raw_contexts));
        if !SerializedHandleChecker::check_global_and_eternal_handles(handle_checker) {
            rt::fatal!(v8_fatal, c"CheckGlobalAndEternalHandles failed");
        }
        // Create a vector with all embedder fields serializers.
        rt::scoped!(vector<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>, raw_callbacks = vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::new());
        vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::reserve(
            &raw mut raw_callbacks,
            num_contexts,
        );
        for i in 0..num_contexts {
            vector::<SerializeEmbedderFieldsCallback, allocator<SerializeEmbedderFieldsCallback>>::push_back_copy_6(
                &raw mut raw_callbacks,
                &raw const (*vector::<SerializableContext, allocator<SerializableContext>>::index_mut(
                    &raw mut (*this).contexts,
                    i,
                ))
                .callback,
            );
        }
        vector::<SerializableContext, allocator<SerializableContext>>::clear(&raw mut (*this).contexts);
        Snapshot::create(
            (*this).isolate,
            &raw mut raw_contexts,
            &raw const raw_callbacks,
            safepoint_scope,
            &raw const no_gc_from_here_on,
            serializer_flags,
        )
    }

    pub unsafe fn from_snapshot_creator(snapshot_creator: *mut SnapshotCreator) -> *mut Self {
        (*snapshot_creator).impl_
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/snapshot.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
