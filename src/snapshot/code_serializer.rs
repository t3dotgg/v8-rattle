// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h

use crate::instance_types;
use crate::imports::{sha256_final, sha256_init, sha256_update, stdout};
use crate::include::v8_internal::{ExternalPointerTag, MB, NULL_ADDRESS};
use crate::include::v8_maybe::Dtor;
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::include::v8_script::{BufferPolicy, CachedData, CompatibilityCheckResult};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{copy_n, fill_n};
use crate::lib::array::{array, eq};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::openssl::sha2::sha256_state_st;
use crate::lib::optional::optional;
use crate::lib::vector::{VectorScriptHandle, vector};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_29, BIT_FIELD_SHIFT_30, BitField};
use crate::src::base::container_utils::contains_external_pointer_tag;
use crate::src::base::logging::{Eq, Ne, check, check_implies, cmp_le_impl_i32_lhs, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::memory::write_little_endian_value;
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_usize, checked_cast_u32_usize, checked_cast_usize};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::baseline::baseline::can_compile_with_baseline;
use crate::src::baseline::baseline_batch_compiler::BaselineBatchCompiler;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::background_merge_task::BackgroundMergeTask;
use crate::src::codegen::compiler::set_script_fields_from_details;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoderValue;
use crate::src::codegen::script_details::ScriptDetails;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, CachedTieringDecision, MAX_INT, POINTER_ALIGNMENT, POINTER_ALIGNMENT_MASK,
    ThreadKind, UINT32_SIZE,
};
use crate::src::copies::base::macros::{is_aligned_i32_isize, is_aligned_isize_isize, is_aligned_usize_isize};
use crate::src::copies::lib::array::Array0ExternalPointerTag;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagList, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, direct_handle_tagged, direct_handle_tagged_local_heap, handle,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::logging::code_events::{CodeTag, Logger};
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, outside_sandbox_cast_2};
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, WeakArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_interpreter_data_heap_object, is_string};
use crate::src::objects::instance_type::{
    is_context, is_instruction_stream, is_js_function, is_js_global_object, is_js_global_proxy, is_map, is_scope_info,
    is_script, is_shared_function_info,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsInterpreterData, Object, WriteBarrierMode, short_print};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::{
    InterpreterData, IsCompiledScope, SharedFunctionInfo, SharedFunctionInfoScriptIterator,
};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::string::{ConsString, FlatContent, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::snapshot_utils;
use crate::src::snapshot::object_deserializer::{ObjectDeserializer, OffThreadObjectDeserializer};
use crate::src::snapshot::references::SerializerReferenceMap;
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::allocation::{VirtualMemory, delete_array_const, get_platform_page_allocator, new_array};
use crate::src::utils::memcopy::copy_bytes;
use crate::src::utils::sha_256::SIZE_OF_SHA256_DIGEST;
use crate::src::utils::utils::printf;
use crate::src::utils::version::Version;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::{PageAllocator, TracingController};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedCachedData {
    pub bits: u8,
    pub data: *const u8,
    pub length: i32,
}

impl AlignedCachedData {
    #[inline(always)]
    pub unsafe fn owns_data(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_owns_data(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn rejected_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_rejected(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

impl AlignedCachedData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).owns_data() {
            delete_array_const((*this).data);
        }
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn rejected(this: *const Self) -> bool { (*this).rejected_bit() }

    #[inline]
    pub unsafe fn reject(this: *mut Self) { (*this).set_rejected(true); }

    #[inline]
    pub unsafe fn has_data_ownership(this: *const Self) -> bool { (*this).owns_data() }

    #[inline]
    pub unsafe fn acquire_data_ownership(this: *mut Self) {
        rt::dcheck!(!(*this).owns_data());
        (*this).set_owns_data(true);
    }

    #[inline]
    pub unsafe fn release_data_ownership(this: *mut Self) {
        rt::dcheck!((*this).owns_data());
        (*this).set_owns_data(false);
    }
}

impl rt::Destroy for AlignedCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlignedCachedData) { AlignedCachedData::destroy(this) }
}

rt::forward!(AlignedCachedData as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

/// For code cache fuzzing. A copy of a code cache that ends right before an
/// inaccessible page, which the sandbox crash filter treats as safe to read.
/// Reads outside the sandbox are not part of the attacker model, but the filter
/// would still report them, and a truncated or malformed untrusted section
/// easily causes small reads past its end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardedCodeCacheForTesting {
    pub memory: VirtualMemory,
    pub guard_page: usize,
    pub data: ConstVector<u8>,
}

impl GuardedCodeCacheForTesting {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data.begin() }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).data.length() }
}

impl rt::Destroy for GuardedCodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut GuardedCodeCacheForTesting) { GuardedCodeCacheForTesting::destroy(this) }
}

// If this fails, update the static_assert AND the code_cache_reject_reason
// histogram definition.
const _: () = assert!(CompatibilityCheckResult::LAST as i32 == 9);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffThreadDeserializeData {
    pub maybe_result: MaybeHandle<SharedFunctionInfo>,
    pub scripts: VectorScriptHandle,
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub sanity_check_result: CompatibilityCheckResult,
    pub source_sanity_check_result: optional<CompatibilityCheckResult>,
}

impl OffThreadDeserializeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            maybe_result: MaybeHandle::new(),
            scripts: VectorScriptHandle::new(),
            persistent_handles: unique_ptr::new(),
            sanity_check_result: CompatibilityCheckResult::Success,
            source_sanity_check_result: optional::<CompatibilityCheckResult>::new_compatibility_check_result(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles,
        );
        VectorScriptHandle::destroy(&raw mut (*this).scripts);
    }

    #[inline]
    pub unsafe fn has_result(this: *const Self) -> bool { !(*this).maybe_result.base.is_null() }
}

/// Wrapper around ScriptData to provide code-serializer-specific functionality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeData {
    pub base: SerializedData,
}

impl SerializedCodeData {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self { base: SerializedData::new_move(other as *mut SerializedData) };
        this.base.vptr = rt::table!(SERIALIZED_CODE_DATA_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SerializedData::destroy(this as *mut SerializedData); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceHash {
    pub data: array<u8, 32>,
}

impl SourceHash {
    pub const SIZE: u32 = SIZE_OF_SHA256_DIGEST as u32;

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { array::data(&raw const (*this).data) }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).data, &raw const (*other).data)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn construct(this: *mut Self, bytes: *const u8) {
        rt::memmove_inline(array::data_mut(&raw mut (*this).data), bytes, 32usize);
    }
}

impl SerializedCodeData {
    /// The data header consists of uint32_t-sized entries (except for the 256-bit
    /// source hash):
    pub const VERSION_HASH_OFFSET: u32 = SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET + UINT32_SIZE as u32;

    pub const SOURCE_HASH_OFFSET: u32 = Self::VERSION_HASH_OFFSET + UINT32_SIZE as u32;

    pub const FLAG_HASH_OFFSET: u32 = Self::SOURCE_HASH_OFFSET.wrapping_add(SIZE_OF_SHA256_DIGEST as u32);

    pub const READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET: u32 = Self::FLAG_HASH_OFFSET + UINT32_SIZE as u32;

    pub const CHECKSUM_OFFSET: u32 = Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET + UINT32_SIZE as u32;

    pub const UNALIGNED_HEADER_SIZE: u32 = Self::CHECKSUM_OFFSET + UINT32_SIZE as u32;

    pub const HEADER_SIZE: u32 =
        ((Self::UNALIGNED_HEADER_SIZE as isize + POINTER_ALIGNMENT_MASK) & !POINTER_ALIGNMENT_MASK) as u32;

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        SerializedData::get_header_value(this as *const SerializedData, SerializedData::PAYLOAD_LENGTH_OFFSET) == 0
    }

    #[inline]
    pub unsafe fn new(data: *const u8, size: i32) -> Self {
        let mut this = Self { base: SerializedData::with_data(data as *mut u8, size) };
        this.base.vptr = rt::table!(SERIALIZED_CODE_DATA_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn checksummed_content(this: *const Self) -> ConstVector<u8> {
        ConstVector::with_data(
            (*this).base.data.offset(Self::HEADER_SIZE as isize),
            (*this).base.size.wrapping_sub(Self::HEADER_SIZE) as usize,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeDataVtable {
    pub destroy: unsafe fn(*mut SerializedCodeData),
    pub delete: unsafe fn(*mut SerializedCodeData),
}

impl rt::Destroy for SerializedCodeData {
    #[inline(always)]
    unsafe fn destroy(this: *mut SerializedCodeData) { SerializedCodeData::destroy(this) }
}

pub static SERIALIZED_CODE_DATA_VTABLE: rt::Const<(rt::VTable<SerializedCodeDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializedCodeDataVtable {
            destroy: SerializedCodeData::destroy,
            delete: |p0| unsafe {
                SerializedCodeData::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(SourceHash as Eq<*const SourceHash>: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(SourceHash as Ne: ne(this: *const Self, other: *const Self) -> bool = Self::ne);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSerializer {
    pub base: Serializer,
    pub source_hash: SourceHash,
    pub trusted_serializer: TrustedSectionSerializer,
}

/// The external pointer tags that a code cache may contain.
pub static SERIALIZABLE_EXTERNAL_POINTER_TAGS: rt::Const<Array0ExternalPointerTag> = rt::Const::new(rt::zeroed());

impl CodeSerializer {
    #[inline]
    pub unsafe fn source_hash(this: *const Self) -> SourceHash { (*this).source_hash }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(CODE_SERIALIZER_VTABLE);
        Serializer::output_statistics(this as *mut Serializer, c"CodeSerializer".as_ptr());
        TrustedSectionSerializer::destroy(&raw mut (*this).trusted_serializer);
        Serializer::destroy(this as *mut Serializer);
    }

    #[inline]
    pub unsafe fn trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        &raw mut (*this).trusted_serializer
    }

    /// Slices usually refer to the script source (e.g. debug magic comment
    /// values), which is an attached object: off-thread deserialization attaches
    /// a placeholder instead of the source.
    #[inline]
    pub unsafe fn serialize_sliced_strings_as_sequential_strings(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSerializerVtable {
    pub destroy: unsafe fn(*mut CodeSerializer),
    pub delete: unsafe fn(*mut CodeSerializer),
    pub visit_root_pointers: unsafe fn(*mut CodeSerializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut CodeSerializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut CodeSerializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut CodeSerializer, usize, usize),
    pub synchronize: unsafe fn(*mut CodeSerializer, u32),
    pub collector: unsafe fn(*const CodeSerializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut CodeSerializer, usize),
    pub serialize_object_impl: unsafe fn(*mut CodeSerializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut CodeSerializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const CodeSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut CodeSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut CodeSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for CodeSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeSerializer) { CodeSerializer::destroy(this) }
}

pub static CODE_SERIALIZER_VTABLE: rt::Const<(rt::VTable<CodeSerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeSerializerVtable {
        destroy: CodeSerializer::destroy,
        delete: |p0| unsafe {
            CodeSerializer::destroy(p0);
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
            CodeSerializer::serialize_deferred_object(p0, rt::same_bytes(p1))
        },
        serialize_object_impl: |p0, p1, p2| unsafe {
            CodeSerializer::serialize_object_impl(p0, rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
        },
        must_be_deferred: |p0, p1| unsafe { Serializer::must_be_deferred(p0 as *mut Serializer, rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: CodeSerializer::serialize_sliced_strings_as_sequential_strings,
        trusted_serializer: CodeSerializer::trusted_serializer,
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            CodeSerializer::serialize_trusted_external_reference(p0, rt::same_bytes(p1), p2)
        },
    },
},));

impl AlignedCachedData {
    // OpenSSL 3.0+ deprecates the low-level SHA256_Init/Update/Final API, which
    // remains the standard streaming SHA-256 interface in BoringSSL. Suppress the
    // deprecation warning when building against OpenSSL (e.g. in Node.js).

    pub unsafe fn construct(this: *mut Self, data: *const u8, length: i32) {
        (*this).bits = 0;
        (*this).data = data;
        (*this).length = length;
        if !is_aligned_isize_isize(data as usize as isize, POINTER_ALIGNMENT) {
            let copy = new_array::<u8>(length as usize);
            rt::dcheck!(is_aligned_isize_isize(copy as usize as isize, POINTER_ALIGNMENT));
            copy_bytes(copy, data, length as usize);
            (*this).data = copy;
            Self::acquire_data_ownership(this);
        }
    }
}

impl GuardedCodeCacheForTesting {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self, data: *const u8, length: i32) {
        VirtualMemory::construct(&raw mut (*this).memory);
        (*this).guard_page = NULL_ADDRESS;
        (*this).data = ConstVector::new();
        let page_allocator = get_platform_page_allocator();
        let page_size = PageAllocator::allocate_page_size(page_allocator);
        let data_size = round_up_usize(checked_cast_usize(length), page_size as isize);
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_with_page_allocator(
                t.p(),
                page_allocator,
                data_size.wrapping_add(page_size),
                PageAllocatorAllocationHint::new(),
                page_size,
                PageAllocatorPermission::NoAccess,
            );
            VirtualMemory::assign_move(&raw mut (*this).memory, t.live());
        }
        check!(VirtualMemory::is_reserved(&raw const (*this).memory), c"memory_.IsReserved()");
        check!(
            VirtualMemory::set_permissions(
                &raw mut (*this).memory,
                VirtualMemory::address(&raw const (*this).memory),
                data_size,
                PageAllocatorPermission::ReadWrite
            ),
            c"memory_.SetPermissions(memory_.address(), data_size, PageAllocator::kReadWrite)"
        );
        (*this).guard_page = VirtualMemory::address(&raw const (*this).memory).wrapping_add(data_size);
        // Code cache sizes are pointer-aligned, so AlignedCachedData uses the copy as
        // is.
        check!(is_aligned_i32_isize(length, POINTER_ALIGNMENT), c"IsAligned(length, kPointerAlignment)");
        let copy = (*this).guard_page.wrapping_sub(length as usize) as *mut u8;
        copy_n(data, length, copy);
        (*this).data = vector_of_with_size::<_, Vector<u8>>(copy, length as usize).to_vector();
    }

    pub unsafe fn destroy(this: *mut Self) { VirtualMemory::destroy(&raw mut (*this).memory); }
}

impl CodeSerializer {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, source_hash: SourceHash) {
        Serializer::construct(this as *mut Serializer, isolate, Snapshot::DEFAULT_SERIALIZER_FLAGS);
        *(this as *mut *const rt::Table) = rt::table!(CODE_SERIALIZER_VTABLE);
        (*this).source_hash = source_hash;
        TrustedSectionSerializer::construct(&raw mut (*this).trusted_serializer, isolate, this as *mut Serializer);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize(isolate: *mut Isolate, info: Handle<SharedFunctionInfo>) -> *mut CachedData {
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::compile_serialize(Isolate::counters(isolate)),
                ptr::null_mut()
            )
        );
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC101.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.compile".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC101.p(),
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
                c"V8.CompileSerialize".as_ptr(),
                ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            ElapsedTimer::start(&raw mut timer);
        }
        let script = DirectHandle::with_object(
            cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(info.arrow().arrow())),
            isolate,
        );
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"[Serializing from".as_ptr(), rt::va!());
            short_print(Script::name(script.arrow().arrow().arrow()), *stdout.p());
            printf(c"]\n".as_ptr(), rt::va!());
        }
        // Serialize code object.
        let source = DirectHandle::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(Script::source(script.arrow().arrow().arrow())),
            isolate,
        );
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if Script::is_wrapped(script.arrow().arrow().arrow()) {
            wrapped_arguments =
                DirectHandle::with_object(Script::wrapped_arguments(script.arrow().arrow().arrow()), isolate);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            cs = Self::construct(isolate, {
                rt::local!(
                    v = SourceHash::construct_with_source(
                        source,
                        wrapped_arguments,
                        Script::origin_options(script.arrow().arrow().arrow()),
                        isolate
                    )
                );
                *v
            })
        );
        SerializerReferenceMap::add_attached_reference(
            Serializer::reference_map(cs as *mut Serializer),
            source.deref().base,
        );
        let cached_data = Self::serialize_shared_function_info(cs, info);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            printf(c"[Serializing to %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        let result = rt::operator_new(size_of::<CachedData>()) as *mut CachedData;
        CachedData::construct(
            result,
            AlignedCachedData::data(cached_data),
            AlignedCachedData::length(cached_data),
            BufferPolicy::BufferOwned,
        );
        AlignedCachedData::release_data_ownership(cached_data);
        if !cached_data.is_null() {
            AlignedCachedData::destroy(cached_data);
            rt::operator_delete(cached_data as *mut rt::c_void);
        }
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC101: rt::Global<isize> = rt::Global::new(0);

impl CodeSerializer {
    pub unsafe fn serialize_shared_function_info(
        this: *mut Self,
        info: Handle<SharedFunctionInfo>,
    ) -> *mut AlignedCachedData {
        if !Isolate::requires_bytecode_for_code_coverage(Serializer::isolate(this as *const Serializer)) {
            RootVisitor::visit_root_pointer(
                this as *mut RootVisitor,
                Root::HandleScope,
                ptr::null(),
                FullObjectSlot::with_ptr_ptr(info.base.location()),
            );
            Serializer::serialize_deferred_objects(this as *mut Serializer);
            TrustedSectionSerializer::serialize_exports(&raw mut (*this).trusted_serializer);
            TrustedSectionSerializer::finish_section(&raw mut (*this).trusted_serializer);
            Serializer::finish_untrusted_section(this as *mut Serializer);
        }
        rt::object!(
            data = SerializedCodeData::construct_with_untrusted_payload(
                Serializer::payload(this as *const Serializer),
                TrustedSectionSerializer::external_references_payload(&raw const (*this).trusted_serializer),
                Serializer::payload(&raw const (*this).trusted_serializer.base),
                this
            )
        );
        SerializedCodeData::get_script_data(data)
    }

    pub unsafe fn serialize_trusted_external_reference(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        if !true {
            return false;
        }
        // The tag is read from the external pointer table entry that an in-sandbox
        // object refers to, so it can be the tag of any entry.
        sbxcheck!(
            contains_external_pointer_tag(*SERIALIZABLE_EXTERNAL_POINTER_TAGS.p(), &raw const tag),
            c"base::contains(kSerializableExternalPointerTags, tag)"
        );
        Serializer::serialize_trusted_external_reference(this as *mut Serializer, reference, tag)
    }

    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        mut obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        // NOTE(mmarchini): If we try to serialize an InterpreterData our process
        // will crash since it stores a code object. Instead, we serialize the
        // bytecode array stored within the InterpreterData, which is the important
        // information. On deserialization we'll create our code objects again, if
        // --interpreted-frames-native-stack is on. See v8:9122 for more context
        if Isolate::interpreted_frames_native_stack(Serializer::isolate(this as *const Serializer))
            && is_interpreter_data_heap_object(obj.deref_heap_object())
        {
            obj = Handle::<HeapObject>::from_handle(handle::<BytecodeArray, Tagged<BytecodeArray>>(
                InterpreterData::bytecode_array(
                    outside_sandbox_cast_2::<InterpreterData, _, TaggedHeapObject, CastTraitsInterpreterData>(
                        obj,
                        SourceLocation::current_if_debug(),
                    )
                    .arrow()
                    .arrow(),
                ),
                Serializer::isolate(this as *const Serializer),
            ));
        }
        let raw = obj.deref_heap_object();
        if Serializer::serialize_trusted_export(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::serialize_root(this as *mut Serializer, raw) {
            return;
        }
        if Serializer::serialize_read_only_object_reference(this as *mut Serializer, raw, &raw mut (*this).base.sink) {
            return;
        }
        if Serializer::serialize_back_reference(this as *mut Serializer, raw) {
            return;
        }
        // DCHECK(!trusted_serializer.reference_map_contains(obj));
        let instance_type = Map::instance_type(HeapObject::map(raw.arrow()).arrow());
        check!(!is_instruction_stream(instance_type), c"!InstanceTypeChecker::IsInstructionStream(instance_type)");
        // Past this point we should not see any (context-specific) maps anymore.
        check!(!is_map(instance_type), c"!InstanceTypeChecker::IsMap(instance_type)");
        // There should be no references to the global object embedded.
        check!(!is_js_global_proxy(instance_type) && !is_js_global_object(instance_type), c"!InstanceTypeChecker::IsJSGlobalProxy(instance_type) && !InstanceTypeChecker::IsJSGlobalObject(instance_type)");
        // Embedded FixedArrays that need rehashing must support rehashing.
        check_implies!(
            HeapObject::needs_rehashing(obj.arrow_heap_object().arrow()),
            HeapObject::can_be_rehashed(obj.arrow_heap_object().arrow()),
            c"obj->NeedsRehashing() implies obj->CanBeRehashed()"
        );
        // We expect no instantiated function objects or contexts.
        check!(
            !is_js_function(instance_type) && !is_context(instance_type),
            c"!InstanceTypeChecker::IsJSFunction(instance_type) && !InstanceTypeChecker::IsContext(instance_type)"
        );
        Self::serialize_generic(this, obj, slot_type);
    }

    pub unsafe fn serialize_deferred_object(this: *mut Self, obj: Handle<HeapObject>) {
        Self::serialize_generic(this, obj, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn serialize_generic(
        this: *mut Self,
        heap_object: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        let roots = ReadOnlyRoots::from_isolate(Serializer::isolate(this as *const Serializer));
        let instance_type = Map::instance_type(HeapObject::map(heap_object.arrow_heap_object().arrow()).arrow());
        if is_script(instance_type) {
            let script_obj = cast::<Script, HeapObject, _, Tagged<Script>>(heap_object.deref_heap_object());
            // DCHECK(!script_obj->has_eval_origin());
            // We don't want to serialize host options to avoid serializing
            // unnecessary object graph.
            let host_options = direct_handle_tagged::<FixedArray, Tagged<FixedArray>>(
                Script::host_defined_options(script_obj.arrow()),
                Serializer::isolate(this as *const Serializer),
            );
            Script::set_host_defined_options(
                script_obj.arrow(),
                Tagged::from_tagged_read_only(roots.empty_fixed_array()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(
                        this as *mut Serializer,
                        heap_object,
                        &raw mut (*this).base.sink
                    )
                );
                SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
            }
            let script_obj = cast::<Script, HeapObject, _, Tagged<Script>>(heap_object.deref_heap_object());
            Script::set_host_defined_options(
                script_obj.arrow(),
                host_options.deref(),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return;
        } else if is_shared_function_info(instance_type) {
            let mut debug_info = DirectHandle::<DebugInfo>::new();
            let mut cached_tiering_decision = CachedTieringDecision::Pending;
            let mut restore_bytecode = false;
            let sfi =
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object.deref_heap_object());
            // DCHECK(!sfi->is_api_function());
            let mut maybe_debug_info =
                SharedFunctionInfo::try_get_debug_info(sfi.arrow(), Serializer::isolate(this as *const Serializer));
            if maybe_debug_info.to_bool() {
                debug_info = direct_handle_tagged::<DebugInfo, Tagged<DebugInfo>>(
                    *optional::value_mut(&raw mut maybe_debug_info),
                    Serializer::isolate(this as *const Serializer),
                );
                // Clear debug info.
                if DebugInfo::has_instrumented_bytecode_array(debug_info.arrow().arrow().arrow()) {
                    restore_bytecode = true;
                    SharedFunctionInfo::set_active_bytecode_array(
                        sfi.arrow(),
                        DebugInfo::original_bytecode_array_isolate(
                            debug_info.arrow().arrow().arrow(),
                            Serializer::isolate(this as *const Serializer),
                        ),
                        IsolateForSandbox::new(Serializer::isolate(this as *const Serializer)),
                    );
                }
            }
            if V8_FLAGS.profile_guided_optimization.to_value() {
                cached_tiering_decision = SharedFunctionInfo::cached_tiering_decision(sfi.arrow());
                if cached_tiering_decision as i32 > CachedTieringDecision::EarlySparkplug as i32 {
                    SharedFunctionInfo::set_cached_tiering_decision(sfi.arrow(), CachedTieringDecision::EarlySparkplug);
                }
            }
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(
                        this as *mut Serializer,
                        heap_object,
                        &raw mut (*this).base.sink
                    )
                );
                SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
            }
            let sfi =
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object.deref_heap_object());
            if restore_bytecode {
                SharedFunctionInfo::set_active_bytecode_array(
                    sfi.arrow(),
                    DebugInfo::debug_bytecode_array(debug_info.arrow().arrow().arrow()),
                    IsolateForSandbox::new(Serializer::isolate(this as *const Serializer)),
                );
            }
            if V8_FLAGS.profile_guided_optimization.to_value()
                && cached_tiering_decision as i32 > CachedTieringDecision::EarlySparkplug as i32
            {
                SharedFunctionInfo::set_cached_tiering_decision(sfi.arrow(), cached_tiering_decision);
            }
            return;
        } else if is_scope_info(instance_type) {
            // TODO(ishell): define a dedicated instance type for DependentCode and
            // serialize DependentCode objects as an empty_dependent_code instead
            // of customizing ScopeInfo serialization.
            const { assert!(instance_types::DEPENDENT_CODE_TYPE as i32 == instance_types::WEAK_ARRAY_LIST_TYPE as i32) };
            let scope_info = cast::<ScopeInfo, HeapObject, _, Handle<ScopeInfo>>(heap_object);
            let mut dependent_code = DirectHandle::<DependentCode>::new();
            let mut restore_dependent_code = false;
            if ScopeInfo::sloppy_eval_can_extend_vars(scope_info.arrow().arrow()) {
                // If |scope_info| has a dependent code field, serialize it as an empty
                // dependent code in order to avoid accidental serialization of optimized
                // code.
                let empty_dependent_code = DependentCode::empty_dependent_code(&ReadOnlyRoots::from_isolate(
                    Serializer::isolate(this as *const Serializer),
                ));
                if ScopeInfo::dependent_code(scope_info.arrow().arrow()).base.base.ne(empty_dependent_code.base.base) {
                    dependent_code = direct_handle_tagged::<DependentCode, Tagged<DependentCode>>(
                        ScopeInfo::dependent_code(scope_info.arrow().arrow()),
                        Serializer::isolate(this as *const Serializer),
                    );
                    restore_dependent_code = true;
                    ScopeInfo::set_dependent_code(
                        scope_info.arrow().arrow(),
                        empty_dependent_code,
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            }
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(
                        this as *mut Serializer,
                        Handle::from_handle(scope_info),
                        &raw mut (*this).base.sink
                    )
                );
                SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
            }
            if restore_dependent_code {
                ScopeInfo::set_dependent_code(
                    scope_info.arrow().arrow(),
                    dependent_code.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            return;
        }
        // Object has not yet been serialized.  Serialize it here.
        rt::scoped!(
            SerializerObjectSerializer,
            serializer =
                SerializerObjectSerializer::new(this as *mut Serializer, heap_object, &raw mut (*this).base.sink)
        );
        SerializerObjectSerializer::serialize(&raw mut serializer, slot_type);
    }
}

/// NOTE(mmarchini): when v8_flags.interpreted_frames_native_stack is on, we want
/// to create duplicates of InterpreterEntryTrampoline for the deserialized
/// functions, otherwise we'll call the builtin IET for those functions (which
/// is not what a user of this flag wants).
pub unsafe fn create_interpreter_data_for_deserialized_code(
    isolate: *mut Isolate,
    result_sfi: DirectHandle<SharedFunctionInfo>,
    log_code_creation: bool,
) {
    rt::dcheck!(!log_code_creation || Isolate::needs_source_positions(isolate));
    let script = DirectHandle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(result_sfi.arrow().arrow().arrow())),
        isolate,
    );
    if log_code_creation {
        Script::init_line_ends(isolate, script);
    }
    let mut name =
        <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string());
    if is_string(Script::name(script.arrow().arrow().arrow())) {
        name = cast::<String, Object, _, Tagged<String>>(Script::name(script.arrow().arrow().arrow()));
    }
    let name_handle = DirectHandle::with_object(name, isolate);
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut shared_info = SharedFunctionInfoScriptIterator::next(iter);
    while !shared_info.base.is_null() {
        'next: {
            let is_compiled = IsCompiledScope::with_shared(shared_info, isolate);
            if !is_compiled.is_compiled() {
                break 'next;
            }
            // DCHECK(shared_info->has_bytecode_array());
            let sfi = DirectHandle::with_object(shared_info, isolate);
            let bytecode = DirectHandle::with_object(
                SharedFunctionInfo::get_bytecode_array_isolate(sfi.arrow().arrow().arrow(), isolate),
                isolate,
            );
            let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
            let interpreter_data = Factory::new_interpreter_data(Isolate::factory(isolate), bytecode, code);
            if SharedFunctionInfo::has_baseline_code(sfi.arrow().arrow().arrow()) {
                Code::set_bytecode_or_interpreter_data(
                    SharedFunctionInfo::baseline_code(sfi.arrow().arrow().arrow(), ACQUIRE_LOAD).arrow(),
                    TaggedUnion::from_tagged(interpreter_data.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                SharedFunctionInfo::set_interpreter_data(
                    sfi.arrow().arrow().arrow(),
                    isolate,
                    interpreter_data.deref(),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            }
            if !log_code_creation {
                break 'next;
            }
            let abstract_code = cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code);
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                SharedFunctionInfo::start_position(sfi.arrow().arrow().arrow()),
                &raw mut info,
                OffsetFlag::WithOffset,
            );
            let line_num = info.line_start.wrapping_add(1);
            let column_num = info.line_end.wrapping_add(1);
            Logger::code_create_event_shared_function_info_with_line(
                Isolate::logger(isolate),
                CodeTag::Function,
                abstract_code,
                sfi,
                DirectHandle::<Name>::from_direct_handle(name_handle),
                line_num,
                column_num,
            );
        }
        shared_info = SharedFunctionInfoScriptIterator::next(iter);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressOffThreadDeserializeThread {
    pub base: ParkingThread,
    pub isolate: *mut Isolate,
    pub cached_data: *mut AlignedCachedData,
    pub off_thread_data: OffThreadDeserializeData,
}

impl StressOffThreadDeserializeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OffThreadDeserializeData::destroy(&raw mut (*this).off_thread_data);
        ParkingThread::destroy(this as *mut ParkingThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, cached_data: *mut AlignedCachedData) {
        ParkingThread::construct(
            this as *mut ParkingThread,
            &ThreadOptions::with_name(c"StressOffThreadDeserializeThread".as_ptr(), 2 * MB),
        );
        *(this as *mut *const rt::Table) = rt::table!(STRESS_OFF_THREAD_DESERIALIZE_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).cached_data = cached_data;
        (*this).off_thread_data = OffThreadDeserializeData::new();
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                (*this).isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        CodeSerializer::start_deserialize_off_thread(
            local_isolate,
            (*this).cached_data,
            &raw mut (*this).off_thread_data,
        );
    }

    #[inline]
    pub unsafe fn finalize(
        this: *mut Self,
        isolate: *mut Isolate,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        CodeSerializer::finish_off_thread_deserialize(
            isolate,
            &raw mut (*this).off_thread_data,
            (*this).cached_data,
            source,
            script_details,
            ptr::null_mut(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressOffThreadDeserializeThreadVtable {
    pub destroy: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub delete: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub run: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut StressOffThreadDeserializeThread),
    pub dispatch: unsafe fn(*mut StressOffThreadDeserializeThread),
}

impl rt::Destroy for StressOffThreadDeserializeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut StressOffThreadDeserializeThread) { StressOffThreadDeserializeThread::destroy(this) }
}

pub static STRESS_OFF_THREAD_DESERIALIZE_THREAD_VTABLE: rt::Const<(
    rt::VTable<StressOffThreadDeserializeThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StressOffThreadDeserializeThreadVtable {
        destroy: StressOffThreadDeserializeThread::destroy,
        delete: |p0| unsafe {
            StressOffThreadDeserializeThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: StressOffThreadDeserializeThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn finalize_deserialization(
    isolate: *mut Isolate,
    result: DirectHandle<SharedFunctionInfo>,
    timer: *const ElapsedTimer,
    script_details: *const ScriptDetails,
) {
    // Devtools can report time in this function as profiler overhead, since none
    // of the following tasks would need to happen normally.
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"disabled-by-default-v8.compile".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p(),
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
            c"V8.FinalizeDeserialization".as_ptr(),
            ptr::null(),
            NO_ID,
            NO_ID,
            0,
        );
        ScopedTracer::initialize(
            &raw mut trace_event_unique_tracer,
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".as_ptr(),
            h,
        );
    }
    let log_code_creation = Isolate::is_logging_code_creation(isolate);
    if Isolate::interpreted_frames_native_stack(isolate) {
        create_interpreter_data_for_deserialized_code(isolate, result, log_code_creation);
    }
    let script = DirectHandle::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(result.arrow().arrow().arrow())),
        isolate,
    );
    // Reset the script details, including host-defined options.
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), script_details, &raw mut no_gc);
    let needs_source_positions = Isolate::needs_source_positions(isolate);
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::init_line_ends(isolate, script);
    }
    let name = DirectHandle::<String>::with_object(
        if is_string(Script::name(script.arrow().arrow().arrow())) {
            cast::<String, Object, _, Tagged<String>>(Script::name(script.arrow().arrow().arrow()))
        } else {
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
        },
        isolate,
    );
    if V8_FLAGS.log_function_events.to_value() {
        if V8_FLAGS.log.to_value() {
            V8FileLogger::function_event(
                Isolate::v8_file_logger(isolate),
                c"deserialize".as_ptr(),
                Script::id(script.arrow().arrow().arrow()),
                TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(timer)),
                SharedFunctionInfo::start_position(result.arrow().arrow().arrow()),
                SharedFunctionInfo::end_position(result.arrow().arrow().arrow()),
                name.deref(),
            );
        }
    }
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = SharedFunctionInfoScriptIterator::next(iter);
    while !info.base.is_null() {
        'next: {
            if !SharedFunctionInfo::is_compiled(info.arrow()) {
                break 'next;
            }
            let shared_info = DirectHandle::with_object(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
            }
            let mut pos_info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                SharedFunctionInfo::start_position(shared_info.arrow().arrow().arrow()),
                &raw mut pos_info,
                OffsetFlag::WithOffset,
            );
            let line_num = pos_info.line.wrapping_add(1);
            let column_num = pos_info.column.wrapping_add(1);
            Logger::code_create_event_shared_function_info_with_line(
                Isolate::logger(isolate),
                if SharedFunctionInfo::is_toplevel(shared_info.arrow().arrow().arrow()) {
                    CodeTag::Script
                } else {
                    CodeTag::Function
                },
                direct_handle_tagged::<AbstractCode, Tagged<AbstractCode>>(
                    SharedFunctionInfo::abstract_code(shared_info.arrow().arrow().arrow(), isolate),
                    isolate,
                ),
                shared_info,
                DirectHandle::<Name>::from_direct_handle(name),
                line_num,
                column_num,
            );
        }
        info = SharedFunctionInfoScriptIterator::next(iter);
    }
}

/// Devtools can report time in this function as profiler overhead, since none
/// of the following tasks would need to happen normally.
pub static TRACE_EVENT_UNIQUE_ATOMIC413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn baseline_batch_compile_if_sparkplug_compiled(isolate: *mut Isolate, script: Tagged<Script>) {
    // Here is main thread, we trigger early baseline compilation only in
    // concurrent sparkplug and baseline batch compilation mode which consumes
    // little main thread execution time.
    if V8_FLAGS.concurrent_sparkplug.to_value() && V8_FLAGS.baseline_batch_compilation.to_value() {
        rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script));
        let mut info = SharedFunctionInfoScriptIterator::next(iter);
        while !info.base.is_null() {
            if !matches!(SharedFunctionInfo::cached_tiering_decision(info.arrow()), CachedTieringDecision::Pending)
                && can_compile_with_baseline(isolate, info)
            {
                BaselineBatchCompiler::enqueue_sfi(Isolate::baseline_batch_compiler(isolate), info);
            }
            info = SharedFunctionInfoScriptIterator::next(iter);
        }
    }
}

pub unsafe fn to_string(result: CompatibilityCheckResult) -> *const i8 {
    match result {
        CompatibilityCheckResult::Success => c"success".as_ptr(),
        CompatibilityCheckResult::MagicNumberMismatch => c"magic number mismatch".as_ptr(),
        CompatibilityCheckResult::VersionMismatch => c"version mismatch".as_ptr(),
        CompatibilityCheckResult::SourceMismatch => c"source mismatch".as_ptr(),
        CompatibilityCheckResult::FlagsMismatch => c"flags mismatch".as_ptr(),
        CompatibilityCheckResult::ChecksumMismatch => c"checksum mismatch".as_ptr(),
        CompatibilityCheckResult::InvalidHeader => c"invalid header".as_ptr(),
        CompatibilityCheckResult::LengthMismatch => c"length mismatch".as_ptr(),
        CompatibilityCheckResult::ReadOnlySnapshotChecksumMismatch => c"read-only snapshot checksum mismatch".as_ptr(),
    }
}

impl CodeSerializer {
    pub unsafe fn deserialize(
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
        maybe_cached_script: MaybeDirectHandle<Script>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        if V8_FLAGS.stress_background_compile.to_value() {
            rt::object!(thread = StressOffThreadDeserializeThread::construct(isolate, cached_data));
            check!(Thread::start(thread as *mut Thread), c"thread.Start()");
            ParkingThread::parked_join_local_isolate(
                thread as *mut ParkingThread,
                Isolate::main_thread_local_isolate(isolate),
            );
            return StressOffThreadDeserializeThread::finalize(thread, isolate, source, script_details);
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() || V8_FLAGS.log_function_events.to_value() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments = DirectHandle::from_handle((*script_details).wrapped_arguments.to_handle_checked());
        }
        let mut sanity_check_result = CompatibilityCheckResult::Success;
        rt::object!(
            scd = SerializedCodeData::from_cached_data(
                isolate,
                cached_data,
                {
                    rt::local!(
                        v = SourceHash::construct_with_source(
                            source,
                            wrapped_arguments,
                            (*script_details).origin_options,
                            isolate
                        )
                    );
                    *v
                },
                &raw mut sanity_check_result
            )
        );
        if !matches!(sanity_check_result, CompatibilityCheckResult::Success) {
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(to_string(sanity_check_result)));
            }
            rt::dcheck!(AlignedCachedData::rejected(cached_data));
            Histogram::add_sample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle::new();
        }
        if SerializedCodeData::is_empty(scd) {
            return MaybeDirectHandle::new();
        }
        // Deserialize.
        let maybe_result = ObjectDeserializer::deserialize_shared_function_info(isolate, scd, source);
        let mut result = DirectHandle::<SharedFunctionInfo>::new();
        if !maybe_result.to_handle(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle::new();
        }
        // Check whether the newly deserialized data should be merged into an
        // existing Script from the Isolate compilation cache. If so, perform
        // the merge in a single-threaded manner since this deserialization was
        // single-threaded.
        let mut cached_script = DirectHandle::<Script>::new();
        if maybe_cached_script.to_handle(&raw mut cached_script) {
            rt::object!(merge = BackgroundMergeTask::construct());
            BackgroundMergeTask::set_up_on_main_thread(merge, isolate, cached_script);
            check!(BackgroundMergeTask::has_pending_background_work(merge), c"merge.HasPendingBackgroundWork()");
            let new_script = DirectHandle::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(
                    result.arrow().arrow().arrow(),
                )),
                isolate,
            );
            BackgroundMergeTask::begin_merge_in_background(merge, Isolate::as_local_isolate(isolate), new_script);
            check!(BackgroundMergeTask::has_pending_foreground_work(merge), c"merge.HasPendingForegroundWork()");
            result = DirectHandle::from_handle(BackgroundMergeTask::complete_merge_in_foreground(
                merge, isolate, new_script,
            ));
        }
        let script =
            cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(result.arrow().arrow().arrow()));
        Script::set_deserialized(script.arrow(), true);
        baseline_batch_compile_if_sparkplug_compiled(isolate, script);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            printf(c"[Deserializing from %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        finalize_deserialization(isolate, result, &raw const timer, script_details);
        MaybeDirectHandle::from_direct_handle(HandleScope::close_and_escape::<_, Tagged<SharedFunctionInfo>>(
            &raw mut scope,
            result,
        ))
    }
}

impl OffThreadDeserializeData {
    pub unsafe fn get_only_script(this: *mut Self, heap: *mut LocalHeap) -> DirectHandle<Script> {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, previous_persistent_handles = LocalHeap::detach_persistent_handles(heap));
        LocalHeap::attach_persistent_handles(heap, unique_ptr::new_move(&raw mut (*this).persistent_handles));
        // DCHECK_EQ(scripts.size(), 1);
        // Make a non-persistent handle to return.
        let script = direct_handle_tagged_local_heap(
            (*VectorScriptHandle::index_mut(&raw mut (*this).scripts, 0)).deref(),
            heap,
        );
        // DCHECK_EQ(*script, maybe_result.to_handle_checked()->script());
        unique_ptr::assign_move_unique_ptr(
            &raw mut (*this).persistent_handles,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(heap)).0,
        );
        if previous_persistent_handles.to_bool() {
            LocalHeap::attach_persistent_handles(heap, unique_ptr::new_move(&raw mut previous_persistent_handles));
        }
        script
    }
}

impl CodeSerializer {
    pub unsafe fn start_deserialize_off_thread(
        local_isolate: *mut LocalIsolate,
        cached_data: *mut AlignedCachedData,
        data: *mut OffThreadDeserializeData,
    ) {
        // DCHECK(!local_isolate->heap()->HasPersistentHandles());
        rt::object!(
            scd = SerializedCodeData::from_cached_data_without_source(
                local_isolate,
                cached_data,
                &raw mut (*data).sanity_check_result
            )
        );
        if !matches!((*data).sanity_check_result, CompatibilityCheckResult::Success) {
            // Exit early but don't report yet, we'll re-check this when finishing on
            // the main thread
            rt::dcheck!(AlignedCachedData::rejected(cached_data));
            return;
        }
        if SerializedCodeData::is_empty(scd) {
            return;
        }
        let local_maybe_result =
            OffThreadObjectDeserializer::deserialize_shared_function_info(local_isolate, scd, &raw mut (*data).scripts);
        (*data).maybe_result =
            LocalHeap::new_persistent_maybe_handle(LocalIsolate::heap_mut(local_isolate), local_maybe_result);
        unique_ptr::assign_move_unique_ptr(
            &raw mut (*data).persistent_handles,
            &mut rt::scoped(LocalHeap::detach_persistent_handles(LocalIsolate::heap_mut(local_isolate))).0,
        );
    }

    pub unsafe fn notify_source_text_available(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *const AlignedCachedData,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Only check the source hash against the immutable cached_data header and
        // write the main-thread-only data->source_sanity_check_result field here. Do
        // not read/write data->sanity_check_result or mutate cached_data->reject(),
        // as start_deserialize_off_thread may still be running concurrently on a
        // background thread. Full rejection and histogram reporting happen in
        // finish_off_thread_deserialize.
        rt::object!(scd = SerializedCodeData::construct(cached_data));
        let sanity_check_result =
            SerializedCodeData::sanity_check_just_source_isolate(scd, isolate, source, script_details);
        (*data).source_sanity_check_result = optional::from_value_ref(sanity_check_result);
        matches!(sanity_check_result, CompatibilityCheckResult::Success)
    }

    pub unsafe fn finish_off_thread_deserialize(
        isolate: *mut Isolate,
        data: *mut OffThreadDeserializeData,
        cached_data: *mut AlignedCachedData,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
        background_merge_task: *mut BackgroundMergeTask,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() || V8_FLAGS.log_function_events.to_value() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        // Do a source sanity check now that we have the source. It's important for
        // from_partially_sanity_checked_cached_data call that the sanity_check_result
        // holds the result of the off-thread sanity check.
        let mut sanity_check_result = (*data).sanity_check_result;
        rt::object!(
            scd = SerializedCodeData::from_partially_sanity_checked_cached_data(
                isolate,
                cached_data,
                data,
                source,
                script_details,
                &raw mut sanity_check_result
            )
        );
        if !matches!(sanity_check_result, CompatibilityCheckResult::Success) {
            // The only case where the deserialization result could exist despite a
            // check failure is on a source mismatch, since we can't test for this
            // off-thread.
            rt::dcheck!(
                !!(*data).maybe_result.base.is_null()
                    || matches!(sanity_check_result, CompatibilityCheckResult::SourceMismatch)
            );
            // The only kind of sanity check we can't test for off-thread is a source
            // mismatch.
            rt::dcheck!(
                !(sanity_check_result != (*data).sanity_check_result)
                    || matches!(sanity_check_result, CompatibilityCheckResult::SourceMismatch)
            );
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Cached code failed check: %s]\n".as_ptr(), rt::va!(to_string(sanity_check_result)));
            }
            rt::dcheck!(AlignedCachedData::rejected(cached_data));
            Histogram::add_sample(
                Counters::code_cache_reject_reason(Isolate::counters(isolate)),
                sanity_check_result as i32,
            );
            return MaybeDirectHandle::new();
        }
        let mut result = Handle::<SharedFunctionInfo>::new();
        if !(*data).maybe_result.to_handle(&raw mut result) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Off-thread deserializing failed]\n".as_ptr(), rt::va!());
            }
            return MaybeDirectHandle::new();
        }
        // Change the result persistent handle into a regular handle.
        // DCHECK(data.persistent_handles->Contains(result.location()));
        result = handle::<SharedFunctionInfo, Tagged<SharedFunctionInfo>>(result.deref(), isolate);
        if !background_merge_task.is_null() && BackgroundMergeTask::has_pending_foreground_work(background_merge_task) {
            // DCHECK_EQ(data.scripts.size(), 1);
            let new_script = DirectHandle::from_handle(*VectorScriptHandle::index_mut(&raw mut (*data).scripts, 0));
            result = BackgroundMergeTask::complete_merge_in_foreground(background_merge_task, isolate, new_script);
        // DCHECK(Object::strict_equals(Cast<Script>(result->script())->source(), *source));
        // DCHECK(isolate->factory()->script_list()->Contains(MakeWeak(result->script())));
        } else {
            let result_script = DirectHandle::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(SharedFunctionInfo::script(result.arrow().arrow())),
                isolate,
            );
            // Fix up the source on the script. This should be the only deserialized
            // script, and the off-thread deserializer should have set its source to the
            // empty string. In debug mode the code cache does contain the original
            // source.
            // DCHECK_EQ(data.scripts.size(), 1);
            // DCHECK_EQ(*result_script, *data.scripts[0]);
            // Check whether the source is reclaimed (replaced by empty string) or
            // unreclaimable (already a read-only string).
            check!(
                HeapLayout::in_read_only_space(Script::source(result_script.arrow().arrow().arrow()).base),
                c"HeapLayout::InReadOnlySpace(result_script->source())"
            );
            Script::set_source_isolate(isolate, result_script, source);
            // Fix up the script list to include the newly deserialized script.
            let mut list = Factory::script_list(Isolate::factory(isolate));
            for script in rt::values(
                VectorScriptHandle::begin_mut(&raw mut (*data).scripts).__i,
                VectorScriptHandle::end_mut(&raw mut (*data).scripts).__i,
            ) {
                Script::set_deserialized(script.arrow().arrow(), true);
                baseline_batch_compile_if_sparkplug_compiled(isolate, script.deref());
                // DCHECK(data.persistent_handles->Contains(script.location()));
                list = WeakArrayList::add_to_end(
                    isolate,
                    list,
                    MaybeObjectDirectHandle::weak(DirectHandle::from_handle_script(script)),
                );
            }
            Heap::set_root_script_list(
                Isolate::heap_mut(isolate),
                TaggedObject::from_tagged_impl(list.deref().base.base),
            );
        }
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let length = AlignedCachedData::length(cached_data);
            printf(c"[Finishing off-thread deserialize from %d bytes took %0.3f ms]\n".as_ptr(), rt::va!(length, ms));
        }
        finalize_deserialization(isolate, DirectHandle::from_handle(result), &raw const timer, script_details);
        rt::dcheck!(
            background_merge_task.is_null() || !BackgroundMergeTask::has_pending_foreground_work(background_merge_task)
        );
        MaybeDirectHandle::from_handle(HandleScope::close_and_escape::<_, Tagged<SharedFunctionInfo>>(
            &raw mut scope,
            result,
        ))
    }
}

impl SerializedCodeData {
    /// Used when producing. The trusted section starts with the external
    /// references.
    pub unsafe fn construct_with_untrusted_payload(
        this: *mut Self,
        untrusted_payload: *const vector<u8, allocator<u8>>,
        external_references_payload: *const vector<u8, allocator<u8>>,
        trusted_payload: *const vector<u8, allocator<u8>>,
        cs: *const CodeSerializer,
    ) {
        let made = SerializedData::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        (*this).base.vptr = rt::table!(SERIALIZED_CODE_DATA_VTABLE);
        // Allocate backing store and create result data.
        SerializedData::allocate_with_payload(
            this as *mut SerializedData,
            Self::HEADER_SIZE,
            untrusted_payload,
            external_references_payload,
            trusted_payload,
        );
        let _cmp = cmp_le_impl_i32_lhs((*this).base.size, MAX_INT);
        rt::check!(_cmp, v8_fatal, c"size_ <= kMaxInt");
        // DCHECK(is_aligned(size, POINTER_ALIGNMENT));
        // DCHECK(is_aligned(get_header_value(TRUSTED_PAYLOAD_LENGTH_OFFSET), POINTER_ALIGNMENT));
        // Set header values.
        SerializedData::set_header_value(this as *mut SerializedData, Self::VERSION_HASH_OFFSET, Version::hash());
        Self::set_header_source_hash(this, &CodeSerializer::source_hash(cs));
        SerializedData::set_header_value(this as *mut SerializedData, Self::FLAG_HASH_OFFSET, FlagList::hash());
        SerializedData::set_header_value(
            this as *mut SerializedData,
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            Snapshot::extract_read_only_snapshot_checksum(Isolate::snapshot_blob(Serializer::isolate(
                cs as *const Serializer,
            ))),
        );
        // Zero out any padding in the header.
        const { assert!(Self::UNALIGNED_HEADER_SIZE <= Self::HEADER_SIZE) };
        fill_n(
            (*this).base.data.offset(Self::UNALIGNED_HEADER_SIZE as isize),
            Self::HEADER_SIZE - Self::UNALIGNED_HEADER_SIZE,
            &0,
        );
        let checksum: u32 = if V8_FLAGS.verify_snapshot_checksum.to_value() {
            snapshot_utils::checksum(Self::checksummed_content(this))
        } else {
            0
        };
        SerializedData::set_header_value(this as *mut SerializedData, Self::CHECKSUM_OFFSET, checksum);
    }

    pub unsafe fn sanity_check(
        this: *const Self,
        expected_ro_snapshot_checksum: u32,
        expected_source_hash: SourceHash,
    ) -> CompatibilityCheckResult {
        let result = Self::sanity_check_without_source(this, expected_ro_snapshot_checksum);
        if !matches!(result, CompatibilityCheckResult::Success) {
            return result;
        }
        Self::sanity_check_just_source(this, expected_source_hash)
    }

    pub unsafe fn sanity_check_just_source_isolate(
        this: *const Self,
        isolate: *mut Isolate,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
    ) -> CompatibilityCheckResult {
        let mut wrapped_arguments = DirectHandle::<FixedArray>::new();
        if !(*script_details).wrapped_arguments.base.is_null() {
            wrapped_arguments = DirectHandle::from_handle((*script_details).wrapped_arguments.to_handle_checked());
        }
        Self::sanity_check_just_source(this, {
            rt::local!(
                v = SourceHash::construct_with_source(
                    source,
                    wrapped_arguments,
                    (*script_details).origin_options,
                    isolate
                )
            );
            *v
        })
    }

    pub unsafe fn sanity_check_just_source(
        this: *const Self,
        expected_source_hash: SourceHash,
    ) -> CompatibilityCheckResult {
        if (*this).base.size < Self::HEADER_SIZE {
            return CompatibilityCheckResult::InvalidHeader;
        }
        let source_hash = Self::get_header_source_hash(this);
        if SourceHash::ne(&raw const source_hash, &raw const expected_source_hash) {
            return CompatibilityCheckResult::SourceMismatch;
        }
        CompatibilityCheckResult::Success
    }

    pub unsafe fn sanity_check_without_source(
        this: *const Self,
        expected_ro_snapshot_checksum: u32,
    ) -> CompatibilityCheckResult {
        if (*this).base.size < Self::HEADER_SIZE {
            return CompatibilityCheckResult::InvalidHeader;
        }
        let magic_number = SerializedData::get_magic_number(this as *const SerializedData);
        if magic_number != SerializedData::MAGIC_NUMBER {
            return CompatibilityCheckResult::MagicNumberMismatch;
        }
        let version_hash = SerializedData::get_header_value(this as *const SerializedData, Self::VERSION_HASH_OFFSET);
        if version_hash != Version::hash() {
            return CompatibilityCheckResult::VersionMismatch;
        }
        let flags_hash = SerializedData::get_header_value(this as *const SerializedData, Self::FLAG_HASH_OFFSET);
        if flags_hash != FlagList::hash() {
            return CompatibilityCheckResult::FlagsMismatch;
        }
        let ro_snapshot_checksum =
            SerializedData::get_header_value(this as *const SerializedData, Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET);
        if ro_snapshot_checksum != expected_ro_snapshot_checksum {
            return CompatibilityCheckResult::ReadOnlySnapshotChecksumMismatch;
        }
        let payload_length =
            SerializedData::get_header_value(this as *const SerializedData, SerializedData::PAYLOAD_LENGTH_OFFSET);
        let max_payload_length = (*this).base.size.wrapping_sub(Self::HEADER_SIZE);
        if payload_length > max_payload_length {
            return CompatibilityCheckResult::LengthMismatch;
        }
        if SerializedData::get_header_value(
            this as *const SerializedData,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
        ) > payload_length
        {
            return CompatibilityCheckResult::LengthMismatch;
        }
        if V8_FLAGS.verify_snapshot_checksum.to_value() {
            let checksum = SerializedData::get_header_value(this as *const SerializedData, Self::CHECKSUM_OFFSET);
            if snapshot_utils::checksum(Self::checksummed_content(this)) != checksum {
                return CompatibilityCheckResult::ChecksumMismatch;
            }
        }
        CompatibilityCheckResult::Success
    }

    pub unsafe fn set_header_source_hash(this: *mut Self, hash: *const SourceHash) {
        rt::memcpy_inline(
            (*this).base.data.offset(Self::SOURCE_HASH_OFFSET as isize) as *mut rt::c_void,
            SourceHash::data(hash) as *const rt::c_void,
            SourceHash::SIZE as usize,
        );
    }

    pub unsafe fn get_header_source_hash(this: *const Self) -> SourceHash {
        rt::local!(v = SourceHash::construct((*this).base.data.offset(Self::SOURCE_HASH_OFFSET as isize)));
        *v
    }
}

pub unsafe fn hash_string(ctx: *mut sha256_state_st, isolate: *mut Isolate, mut string: DirectHandle<String>) {
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    let mut length = String::length(string.arrow().arrow().arrow());
    sha256_update(ctx, &raw mut length as *const rt::c_void, size_of::<u32>());
    rt::scoped!(SharedStringAccessGuardIfNeeded, access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate));
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content_with_access_guard(
        &raw mut flat,
        string.arrow().arrow().arrow(),
        &raw const no_gc,
        &raw const access_guard,
    );
    if FlatContent::is_one_byte(&raw const flat) {
        let chars = FlatContent::to_one_byte_vector(&raw const flat);
        sha256_update(ctx, chars.begin() as *const rt::c_void, chars.length() as usize);
    } else {
        rt::dcheck!(FlatContent::is_two_byte(&raw const flat));
        let chars = FlatContent::to_uc16_vector(&raw const flat);
        sha256_update(
            ctx,
            chars.begin() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u16>()),
        );
    }
}

impl SourceHash {
    pub unsafe fn construct_with_source(
        this: *mut Self,
        source: DirectHandle<String>,
        wrapped_arguments: DirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        isolate: *mut Isolate,
    ) {
        if V8_FLAGS.code_cache_source_hash_sha256.to_value() {
            rt::local!(sha256_state_st, ctx = sha256_init());
            // Hash compilation-affecting metadata bits into the SHA-256 context.
            // Only is_module() in ScriptOriginOptions affects how JS source text is
            // parsed and compiled into bytecode.
            let mut flags: u8 = 0;
            if !wrapped_arguments.is_null() {
                flags |= 1;
            }
            if origin_options.is_module() {
                flags |= 2;
            }
            sha256_update(ctx, &raw mut flags as *const rt::c_void, size_of::<u8>());
            // For compile_function, wrapped_arguments holds the parameter names (while
            // source only holds the function body). Hash the argument count and each
            // length-prefixed parameter string so parameter changes invalidate the
            // cache.
            if !wrapped_arguments.is_null() {
                let mut argc = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                    wrapped_arguments.arrow().arrow().arrow() as *const FixedArrayBase,
                ));
                sha256_update(ctx, &raw mut argc as *const rt::c_void, size_of::<u32>());
                let mut i: u32 = 0;
                while i < argc {
                    let arg = DirectHandle::with_object(
                        cast::<String, Object, _, Tagged<String>>(<TaggedArrayBase<FixedArray, Object>>::get(
                            wrapped_arguments.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                            i,
                        )),
                        isolate,
                    );
                    hash_string(ctx, isolate, arg);
                    i += 1;
                }
            }
            hash_string(ctx, isolate, source);
            sha256_final(array::data_mut(&raw mut (*this).data), ctx);
        } else {
            array::fill(&raw mut (*this).data, &0);
            const {
                assert!(
                    String::MAX_LENGTH <= BitField::<u32, 0, 29, u32>::MAX,
                    "String length must fit into a LengthField"
                )
            };
            let mut hash: u32 = 0;
            hash = BitField::<u32, 0, 29, u32>::update_u32::<
                { BitField::<u32, 0, 29, u32>::MASK_U32 },
                { BitField::<u32, 0, 29, u32>::MAX },
                { BIT_FIELD_SHIFT_0 },
            >(hash, String::length(source.arrow().arrow().arrow()));
            hash = <BitField<bool, 29, 1>>::update::<{ <BitField<bool, 29, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_29 }, 0>(
                hash,
                !wrapped_arguments.is_null(),
            );
            hash = <BitField<bool, 30, 1>>::update::<{ <BitField<bool, 30, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_30 }, 0>(
                hash,
                origin_options.is_module(),
            );
            write_little_endian_value(array::data_mut(&raw mut (*this).data) as usize, hash);
        }
    }
}

impl SerializedCodeData {
    /// Return ScriptData object and relinquish ownership over it to the caller.
    pub unsafe fn get_script_data(this: *mut Self) -> *mut AlignedCachedData {
        rt::dcheck!((*this).base.owns_data);
        let result = rt::operator_new(size_of::<AlignedCachedData>()) as *mut AlignedCachedData;
        AlignedCachedData::construct(result, (*this).base.data, (*this).base.size as i32);
        AlignedCachedData::acquire_data_ownership(result);
        (*this).base.owns_data = false;
        (*this).base.data = ptr::null_mut();
        result
    }

    pub unsafe fn untrusted_payload(this: *const Self) -> ConstVector<u8> {
        let trusted_length = SerializedData::get_header_value(
            this as *const SerializedData,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
        );
        let payload = (*this).base.data.offset(Self::HEADER_SIZE as isize).offset(trusted_length as isize) as *const u8;
        rt::dcheck!(is_aligned_isize_isize(payload as usize as isize, POINTER_ALIGNMENT));
        let length =
            SerializedData::get_header_value(this as *const SerializedData, SerializedData::PAYLOAD_LENGTH_OFFSET)
                .wrapping_sub(trusted_length);
        rt::dcheck!(
            (*this).base.data.offset((*this).base.size as isize) as *const u8 == payload.offset(length as isize)
        );
        ConstVector::with_data(payload, length as usize)
    }

    pub unsafe fn trusted_payload(this: *const Self) -> ConstVector<u8> {
        let payload = (*this).base.data.offset(Self::HEADER_SIZE as isize) as *const u8;
        rt::dcheck!(is_aligned_isize_isize(payload as usize as isize, POINTER_ALIGNMENT));
        let length = SerializedData::get_header_value(
            this as *const SerializedData,
            SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET,
        );
        ConstVector::with_data(payload, length as usize)
    }
}

impl CodeSerializer {
    /// For %GetCodeCache and %ConsumeCodeCache. Returns the untrusted section of
    /// `cache`.
    pub unsafe fn untrusted_payload_for_testing(cache: ConstVector<u8>) -> ConstVector<u8> {
        SerializedCodeData::untrusted_payload(
            &rt::scoped(SerializedCodeData::new(cache.begin(), checked_cast_i32_usize(cache.size()))).0,
        )
    }

    /// Returns `header_and_trusted_section`, followed by `untrusted` and padding,
    /// with the payload length updated.
    pub unsafe fn with_untrusted_payload_for_testing(
        ret: *mut vector<u8, allocator<u8>>,
        header_and_trusted_section: ConstVector<u8>,
        untrusted: ConstVector<u8>,
    ) {
        *ret = vector::with_first_first(header_and_trusted_section.begin(), header_and_trusted_section.end());
        let _result = rt::guard(ret);
        vector::insert_copy_with_last_wrap_iter(
            ret,
            __wrap_iter::from_ptr(vector::end_mut(ret)),
            untrusted.begin(),
            untrusted.end(),
        );
        // Pad like Serializer::pad: get_uint30 always reads 4 bytes, so a stream
        // needs 3 bytes after its last operand even if it is already aligned.
        vector::<u8, allocator<u8>>::insert_str_usize(
            ret,
            __wrap_iter::from_ptr(vector::end_mut(ret)),
            size_of::<i32>() - 1,
            &SerializerDeserializer::NOP,
        );
        while !is_aligned_usize_isize(vector::size(ret), POINTER_ALIGNMENT) {
            vector::push_back(ret, SerializerDeserializer::NOP);
        }
        rt::scoped!(
            SerializedCodeData,
            scd = SerializedCodeData::new(vector::data_mut(ret), checked_cast_i32_usize(vector::size(ret)))
        );
        SerializedData::set_header_value(
            &raw mut scd.base,
            SerializedData::PAYLOAD_LENGTH_OFFSET,
            checked_cast_u32_usize(vector::size(ret).wrapping_sub(SerializedCodeData::HEADER_SIZE as usize)),
        );
        core::mem::forget(_result);
    }
}

impl SerializedCodeData {
    pub unsafe fn construct(this: *mut Self, data: *const AlignedCachedData) {
        let made = SerializedData::with_data(AlignedCachedData::data(data) as *mut u8, AlignedCachedData::length(data));
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        (*this).base.vptr = rt::table!(SERIALIZED_CODE_DATA_VTABLE);
    }

    /// Used when consuming.
    pub unsafe fn from_cached_data(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        expected_source_hash: SourceHash,
        rejection_result: *mut CompatibilityCheckResult,
    ) {
        rt::object!(scd = Self::construct(cached_data));
        *rejection_result = Self::sanity_check(
            scd,
            Snapshot::extract_read_only_snapshot_checksum(Isolate::snapshot_blob(isolate)),
            expected_source_hash,
        );
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            AlignedCachedData::reject(cached_data);
            *ret = Self::new(ptr::null(), 0);
            return;
        }
        *ret = Self::new_move(scd);
    }

    /// For cached data which is consumed before the source is available (e.g.
    /// off-thread).
    pub unsafe fn from_cached_data_without_source(
        ret: *mut Self,
        local_isolate: *mut LocalIsolate,
        cached_data: *mut AlignedCachedData,
        rejection_result: *mut CompatibilityCheckResult,
    ) {
        rt::object!(scd = Self::construct(cached_data));
        *rejection_result = Self::sanity_check_without_source(
            scd,
            Snapshot::extract_read_only_snapshot_checksum(LocalIsolate::snapshot_blob(local_isolate)),
        );
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            AlignedCachedData::reject(cached_data);
            *ret = Self::new(ptr::null(), 0);
            return;
        }
        *ret = Self::new_move(scd);
    }

    /// For cached data which was previously already sanity checked by
    /// from_cached_data_without_source. The rejection result from that call should be
    /// passed into this one.
    pub unsafe fn from_partially_sanity_checked_cached_data(
        ret: *mut Self,
        isolate: *mut Isolate,
        cached_data: *mut AlignedCachedData,
        data: *const OffThreadDeserializeData,
        source: DirectHandle<String>,
        script_details: *const ScriptDetails,
        rejection_result: *mut CompatibilityCheckResult,
    ) {
        // The previous call to from_cached_data_without_source may have already rejected
        // the cached data, so reuse the previous rejection result if it's not a
        // success.
        *rejection_result = (*data).sanity_check_result;
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            // from_cached_data_without_source doesn't check the source, so there can't be
            // a source mismatch.
            rt::dcheck!(!matches!(*rejection_result, CompatibilityCheckResult::SourceMismatch));
            AlignedCachedData::reject(cached_data);
            *ret = Self::new(ptr::null(), 0);
            return;
        }
        rt::object!(scd = Self::construct(cached_data));
        if (*data).source_sanity_check_result.base.base.base.base.base.has_value() {
            // DCHECK_EQ(*data.source_sanity_check_result, scd.sanity_check_just_source(isolate, source, script_details));
            *rejection_result = *optional::deref(&raw const (*data).source_sanity_check_result);
        } else {
            *rejection_result = Self::sanity_check_just_source_isolate(scd, isolate, source, script_details);
        }
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            // This check only checks the source, so the only possible failure is a
            // source mismatch.
            rt::dcheck!(matches!(*rejection_result, CompatibilityCheckResult::SourceMismatch));
            AlignedCachedData::reject(cached_data);
            *ret = Self::new(ptr::null(), 0);
            return;
        }
        *ret = Self::new_move(scd);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/code_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
