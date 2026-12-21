// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/code-serializer.cc, src/snapshot/code-serializer.h

use std::ptr;
use crate::instance_types;
use crate::imports::{sha256_final, sha256_init, sha256_update, stdout};
use crate::include::v8_internal::{ExternalPointerTag, MB, NULL_ADDRESS};
use crate::include::v8_message::ScriptOriginOptions;
use crate::include::v8_platform::{PageAllocatorAllocationHint, PageAllocatorPermission};
use crate::include::v8_script::{BufferPolicy, CachedData, CompatibilityCheckResult};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::algorithm::{copy_n, fill_n};
use crate::lib::array::{array, eq};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::openssl::sha2::sha256_state_st;
use crate::lib::optional::optional_2;
use crate::lib::vector::{VectorScriptHandle, vector};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_29, BIT_FIELD_SHIFT_30, BitField};
use crate::src::base::container_utils::contains_external_pointer_tag;
use crate::src::base::logging::{check, check_implies, cmp_le_impl_lhs_i32, v8_fatal};
use crate::src::base::macros::round_up_usize;
use crate::src::base::memory::write_little_endian_value;
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_usize, checked_cast_u32_usize, checked_cast_usize};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::baseline::baseline::can_compile_with_baseline;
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
    DirectHandle, HandleScope, Handle_2, direct_handle_tagged, direct_handle_tagged_local_heap, handle,
};
use crate::src::handles::local_handles::LocalHandleScope;
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle, MaybeObjectDirectHandle};
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::{ParkingThread, UnparkedScope};
use crate::src::logging::code_events::CodeTag;
use crate::src::logging::counters_scopes::NestedTimedHistogramScope;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, outside_sandbox_cast_handle};
use crate::src::objects::code::Code;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
use crate::src::objects::heap_object::{HeapObject, is_interpreter_data_heap_object, is_string};
use crate::src::objects::instance_type::{
    is_context, is_instruction_stream, is_js_function, is_js_global_object, is_js_global_proxy, is_map, is_scope_info,
    is_script, is_shared_function_info,
};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{CastTraitsInterpreterData, Object, WriteBarrierMode, short_print};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::{OffsetFlag, Script, ScriptPositionInfo};
use crate::src::objects::shared_function_info::{
    InterpreterData, IsCompiledScope, SharedFunctionInfo, SharedFunctionInfoScriptIterator,
};
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::string::{FlatContent, SharedStringAccessGuardIfNeeded, String};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::src::snapshot::snapshot_utils;
use crate::src::snapshot::object_deserializer::{ObjectDeserializer, OffThreadObjectDeserializer};
use crate::src::snapshot::serializer::{Serializer, SerializerObjectSerializer};
use crate::src::snapshot::serializer_deserializer::{SerializerDeserializer, SerializerDeserializerSlotType};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_data::SerializedData;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, add_trace_event,
};
use crate::src::utils::allocation::{VirtualMemory, delete_array, get_platform_page_allocator, new_array};
use crate::src::utils::memcopy::copy_bytes;
use crate::src::utils::sha_256::SIZE_OF_SHA256_DIGEST;
use crate::src::utils::utils::printf;
use crate::src::utils::version::Version;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedCachedData {
    pub bits: u8,
    pub data: Ptr<u8>,
    pub length: i32,
}

impl AlignedCachedData {
    #[inline(always)]
    pub unsafe fn owns_data(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_owns_data(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn rejected_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_rejected(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }
}

impl AlignedCachedData {
    #[inline]
    pub unsafe fn destroy(&self) {
        if self.owns_data() {
            delete_array(self.data);
        }
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn rejected(&self) -> bool { self.rejected_bit() }

    #[inline]
    pub unsafe fn reject(&self) { self.set_rejected(true); }

    #[inline]
    pub unsafe fn has_data_ownership(&self) -> bool { self.owns_data() }

    #[inline]
    pub unsafe fn acquire_data_ownership(&self) {
        rt::dcheck!(!self.owns_data());
        self.set_owns_data(true);
    }

    #[inline]
    pub unsafe fn release_data_ownership(&self) {
        rt::dcheck!(self.owns_data());
        self.set_owns_data(false);
    }
}

impl rt::Destroy for AlignedCachedData {
    #[inline(always)]
    unsafe fn destroy(this: *mut AlignedCachedData) { AlignedCachedData::destroy(&*this) }
}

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
    pub data: Vector<u8>,
}

impl GuardedCodeCacheForTesting {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data.begin() }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.data.length() }
}

impl rt::Destroy for GuardedCodeCacheForTesting {
    #[inline(always)]
    unsafe fn destroy(this: *mut GuardedCodeCacheForTesting) { GuardedCodeCacheForTesting::destroy(&*this) }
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
    pub source_sanity_check_result: optional_2<CompatibilityCheckResult>,
}

impl OffThreadDeserializeData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            maybe_result: MaybeHandle::new(),
            scripts: VectorScriptHandle::new(),
            persistent_handles: unique_ptr::new(),
            sanity_check_result: CompatibilityCheckResult::Success,
            source_sanity_check_result: optional_2::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.persistent_handles.destroy::<(), (), (), ()>();
        self.scripts.destroy();
    }

    #[inline]
    pub unsafe fn has_result(&self) -> bool { !self.maybe_result.is_null() }
}

/// Wrapper around ScriptData to provide code-serializer-specific functionality.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializedCodeData {
    pub base: SerializedData,
}

rt::derives!(SerializedCodeData, base: SerializedData);

impl SerializedCodeData {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: SerializedData::new_move(other.cast()) };
        this.vptr = Ptr::new(rt::table!(SERIALIZED_CODE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { SerializedData::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceHash {
    pub data: array<u8, 32>,
}

impl SourceHash {
    pub const SIZE: u32 = SIZE_OF_SHA256_DIGEST as u32;

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data.data() }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.data.p(), other.data.p()) }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn construct(&self, bytes: Ptr<u8>) { rt::memmove_inline(self.data.data_mut(), bytes, 32usize); }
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
    pub unsafe fn is_empty(&self) -> bool { self.get_header_value(SerializedData::PAYLOAD_LENGTH_OFFSET) == 0 }

    #[inline]
    pub unsafe fn new(data: Ptr<u8>, size: i32) -> Self {
        let mut this = Self { base: SerializedData::with_data(data, size) };
        this.vptr = Ptr::new(rt::table!(SERIALIZED_CODE_DATA_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn checksummed_content(&self) -> Vector<u8> {
        Vector::with_data(
            self.data.offset(Self::HEADER_SIZE as isize),
            self.size.wrapping_sub(Self::HEADER_SIZE) as usize,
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
    unsafe fn destroy(this: *mut SerializedCodeData) { SerializedCodeData::destroy(&*this) }
}

pub static SERIALIZED_CODE_DATA_VTABLE: rt::Const<(rt::VTable<SerializedCodeDataVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializedCodeDataVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSerializer {
    pub base: Serializer,
    pub source_hash: SourceHash,
    pub trusted_serializer: TrustedSectionSerializer,
}

rt::derives!(CodeSerializer, base: Serializer);

/// The external pointer tags that a code cache may contain.
pub static SERIALIZABLE_EXTERNAL_POINTER_TAGS: rt::Const<Array0ExternalPointerTag> = rt::Const::new(rt::zeroed());

impl CodeSerializer {
    #[inline]
    pub unsafe fn source_hash(&self) -> SourceHash { self.source_hash }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_SERIALIZER_VTABLE));
        self.output_statistics(c"CodeSerializer".p());
        self.trusted_serializer.destroy();
        Serializer::destroy(self);
    }

    #[inline]
    pub unsafe fn trusted_serializer(&self) -> Ptr<TrustedSectionSerializer> { self.trusted_serializer.p() }

    /// Slices usually refer to the script source (e.g. debug magic comment
    /// values), which is an attached object: off-thread deserialization attaches
    /// a placeholder instead of the source.
    #[inline]
    pub unsafe fn serialize_sliced_strings_as_sequential_strings(&self) -> bool { true }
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const CodeSerializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut CodeSerializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut CodeSerializer, u32, ExternalPointerTag) -> bool,
}

impl rt::Destroy for CodeSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeSerializer) { CodeSerializer::destroy(&*this) }
}

pub static CODE_SERIALIZER_VTABLE: rt::Const<(rt::VTable<CodeSerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeSerializerVtable {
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
            Ptr::new(p0 as *mut RootVisitor).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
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
        serialize_deferred_object: |p0, p1| unsafe { (*p0).serialize_deferred_object(rt::same_bytes(p1)) },
        serialize_object_impl: |p0, p1, p2| unsafe {
            (*p0).serialize_object_impl(rt::same_bytes(p1), SerializerDeserializerSlotType::from_raw(p2))
        },
        must_be_deferred: |p0, p1| unsafe { Ptr::new(p0 as *mut Serializer).must_be_deferred(rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
            (*p0).serialize_sliced_strings_as_sequential_strings()
        },
        serialize_read_only_pointers_as_raw_data: |p0| unsafe {
            Ptr::new(p0 as *mut Serializer).serialize_read_only_pointers_as_raw_data()
        },
        trusted_serializer: |p0| unsafe {
            let p_ = (*p0).trusted_serializer();
            p_.raw()
        },
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            (*p0).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
        },
    },
},));

impl AlignedCachedData {
    // OpenSSL 3.0+ deprecates the low-level SHA256_Init/Update/Final API, which
    // remains the standard streaming SHA-256 interface in BoringSSL. Suppress the
    // deprecation warning when building against OpenSSL (e.g. in Node.js).

    pub unsafe fn construct(&self, data: Ptr<u8>, length: i32) {
        self.m().bits = 0;
        self.m().data = data;
        self.m().length = length;
        if !is_aligned_isize_isize(data.raw() as usize as isize, POINTER_ALIGNMENT) {
            let copy = new_array::<u8>(length as usize);
            rt::dcheck!(is_aligned_isize_isize(copy.raw() as usize as isize, POINTER_ALIGNMENT));
            copy_bytes(copy, data, length as usize);
            self.m().data = copy;
            self.acquire_data_ownership();
        }
    }
}

impl GuardedCodeCacheForTesting {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, data: Ptr<u8>, length: i32) {
        self.memory.construct();
        self.m().guard_page = NULL_ADDRESS;
        self.m().data = Vector::<u8>::new();
        let page_allocator = get_platform_page_allocator();
        let page_size = page_allocator.allocate_page_size();
        let data_size = round_up_usize(checked_cast_usize(length), page_size as isize);
        {
            rt::object!(
                t = VirtualMemory::construct_with_page_allocator(
                    page_allocator,
                    data_size.wrapping_add(page_size),
                    PageAllocatorAllocationHint::new(),
                    page_size,
                    PageAllocatorPermission::NoAccess
                )
            );
            self.memory.assign_move(t);
        }
        check!(self.memory.is_reserved(), c"memory_.IsReserved()");
        check!(
            self.memory.set_permissions(self.memory.address(), data_size, PageAllocatorPermission::ReadWrite),
            c"memory_.SetPermissions(memory_.address(), data_size, PageAllocator::kReadWrite)"
        );
        self.m().guard_page = self.memory.address().wrapping_add(data_size);
        // Code cache sizes are pointer-aligned, so AlignedCachedData uses the copy as
        // is.
        check!(is_aligned_i32_isize(length, POINTER_ALIGNMENT), c"IsAligned(length, kPointerAlignment)");
        let copy = Ptr::new(self.guard_page.wrapping_sub(length as usize) as *mut u8);
        copy_n::<_, _, u8>(data, length, copy);
        self.m().data = vector_of_with_size(copy, length as usize).to_vector();
    }

    pub unsafe fn destroy(&self) { self.memory.destroy(); }
}

impl CodeSerializer {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, source_hash: SourceHash) {
        Serializer::construct(self, isolate, Snapshot::DEFAULT_SERIALIZER_FLAGS);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CODE_SERIALIZER_VTABLE));
        self.m().source_hash = source_hash;
        self.trusted_serializer.construct(isolate, self.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize(isolate: Ptr<Isolate>, info: Handle_2<SharedFunctionInfo>) -> Ptr<CachedData> {
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(isolate.counters().compile_serialize(), Ptr::null())
        );
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC101.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.compile".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC101.p().raw(),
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
                c"V8.CompileSerialize".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.CompileSerialize".p(),
                h,
            );
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        let script =
            <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(info.script()), isolate);
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"[Serializing from".p(), rt::va!());
            short_print(script.name(), *stdout.p());
            printf(c"]\n".p(), rt::va!());
        }
        // Serialize code object.
        let source = <DirectHandle<String>>::with_object(
            cast::<String, Union<String, Undefined>, _, Tagged<String>>(script.source()),
            isolate,
        );
        let mut wrapped_arguments = <DirectHandle<FixedArray>>::new();
        if script.is_wrapped() {
            wrapped_arguments = <DirectHandle<FixedArray>>::with_object(script.wrapped_arguments(), isolate);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            cs = Self::construct(isolate, {
                rt::local!(
                    v = SourceHash::construct_with_source(source, wrapped_arguments, script.origin_options(), isolate)
                );
                *v
            })
        );
        cs.reference_map().add_attached_reference(source.deref().base);
        let cached_data = cs.serialize_shared_function_info(info);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let length = cached_data.length();
            printf(c"[Serializing to %d bytes took %0.3f ms]\n".p(), rt::va!(length, ms));
        }
        let result = rt::operator_new(size_of::<CachedData>()).cast::<CachedData>();
        result.construct(cached_data.data(), cached_data.length(), BufferPolicy::BufferOwned);
        cached_data.release_data_ownership();
        if !cached_data.is_null() {
            cached_data.destroy();
            rt::operator_delete(cached_data.cast::<rt::c_void>());
        }
        result
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC101: rt::Global<isize> = rt::Global::new(0);

impl CodeSerializer {
    pub unsafe fn serialize_shared_function_info(&self, info: Handle_2<SharedFunctionInfo>) -> Ptr<AlignedCachedData> {
        if !self.isolate().requires_bytecode_for_code_coverage() {
            self.visit_root_pointer(Root::HandleScope, Ptr::null(), FullObjectSlot::with_ptr_ptr(info.base.location()));
            self.serialize_deferred_objects();
            self.trusted_serializer.serialize_exports();
            self.trusted_serializer.finish_section();
            self.finish_untrusted_section();
        }
        rt::object!(
            data = SerializedCodeData::construct_with_untrusted_payload(
                self.payload(),
                self.trusted_serializer.external_references_payload(),
                self.trusted_serializer.payload(),
                self.p()
            )
        );
        data.get_script_data()
    }

    pub unsafe fn serialize_trusted_external_reference(
        &self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        if !true {
            return false;
        }
        // The tag is read from the external pointer table entry that an in-sandbox
        // object refers to, so it can be the tag of any entry.
        sbxcheck!(
            contains_external_pointer_tag(*SERIALIZABLE_EXTERNAL_POINTER_TAGS.p(), tag.p()),
            c"base::contains(kSerializableExternalPointerTags, tag)"
        );
        Serializer::serialize_trusted_external_reference(self, reference, tag)
    }

    pub unsafe fn serialize_object_impl(
        &self,
        mut obj: Handle_2<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        // NOTE(mmarchini): If we try to serialize an InterpreterData our process
        // will crash since it stores a code object. Instead, we serialize the
        // bytecode array stored within the InterpreterData, which is the important
        // information. On deserialization we'll create our code objects again, if
        // --interpreted-frames-native-stack is on. See v8:9122 for more context
        if self.isolate().interpreted_frames_native_stack() && is_interpreter_data_heap_object(obj.deref_heap_object())
        {
            obj = Handle_2::<HeapObject>::from_handle(handle::<_, Handle_2<BytecodeArray>>(
                outside_sandbox_cast_handle::<InterpreterData, CastTraitsInterpreterData>(
                    obj,
                    SourceLocation::current_if_debug(),
                )
                .bytecode_array(),
                self.isolate(),
            ));
        }
        let raw = obj.deref_heap_object();
        if self.serialize_trusted_export(raw) {
            return;
        }
        if self.serialize_root(raw) {
            return;
        }
        if self.serialize_read_only_object_reference(raw, self.sink.p()) {
            return;
        }
        if self.serialize_back_reference(raw) {
            return;
        }
        // DCHECK(!trusted_serializer.reference_map_contains(obj));
        let instance_type = raw.map().instance_type();
        check!(!is_instruction_stream(instance_type), c"!InstanceTypeChecker::IsInstructionStream(instance_type)");
        // Past this point we should not see any (context-specific) maps anymore.
        check!(!is_map(instance_type), c"!InstanceTypeChecker::IsMap(instance_type)");
        // There should be no references to the global object embedded.
        check!(!is_js_global_proxy(instance_type) && !is_js_global_object(instance_type), c"!InstanceTypeChecker::IsJSGlobalProxy(instance_type) && !InstanceTypeChecker::IsJSGlobalObject(instance_type)");
        // Embedded FixedArrays that need rehashing must support rehashing.
        check_implies!(
            obj.needs_rehashing(),
            obj.can_be_rehashed(),
            c"obj->NeedsRehashing() implies obj->CanBeRehashed()"
        );
        // We expect no instantiated function objects or contexts.
        check!(
            !is_js_function(instance_type) && !is_context(instance_type),
            c"!InstanceTypeChecker::IsJSFunction(instance_type) && !InstanceTypeChecker::IsContext(instance_type)"
        );
        self.serialize_generic(obj, slot_type);
    }

    pub unsafe fn serialize_deferred_object(&self, obj: Handle_2<HeapObject>) {
        self.serialize_generic(obj, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn serialize_generic(
        &self,
        heap_object: Handle_2<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let instance_type = heap_object.map().instance_type();
        if is_script(instance_type) {
            let script_obj = cast::<Script, HeapObject, _, Tagged<Script>>(heap_object.deref_heap_object());
            // DCHECK(!script_obj->has_eval_origin());
            // We don't want to serialize host options to avoid serializing
            // unnecessary object graph.
            let host_options = direct_handle_tagged::<FixedArray, _, Handle_2<FixedArray>>(
                script_obj.host_defined_options(),
                self.isolate(),
            );
            script_obj.set_host_defined_options(
                Tagged::from_tagged_read_only(roots.empty_fixed_array()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(self.p().cast(), heap_object, self.sink.p())
                );
                serializer.serialize(slot_type);
            }
            let script_obj = cast::<Script, HeapObject, _, Tagged<Script>>(heap_object.deref_heap_object());
            script_obj.set_host_defined_options(host_options.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            return;
        } else if is_shared_function_info(instance_type) {
            let mut debug_info = <DirectHandle<DebugInfo>>::new();
            let mut cached_tiering_decision = CachedTieringDecision::Pending;
            let mut restore_bytecode = false;
            let sfi =
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object.deref_heap_object());
            // DCHECK(!sfi->is_api_function());
            let maybe_debug_info = sfi.try_get_debug_info(self.isolate());
            if maybe_debug_info.to_bool() {
                debug_info = direct_handle_tagged::<DebugInfo, _, Handle_2<DebugInfo>>(
                    *maybe_debug_info.value_mut(),
                    self.isolate(),
                );
                // Clear debug info.
                if debug_info.has_instrumented_bytecode_array() {
                    restore_bytecode = true;
                    sfi.set_active_bytecode_array(
                        debug_info.original_bytecode_array_isolate(self.isolate()),
                        IsolateForSandbox::from_isolate(self.isolate()),
                    );
                }
            }
            if V8_FLAGS.profile_guided_optimization.to_value() {
                cached_tiering_decision = sfi.cached_tiering_decision();
                if cached_tiering_decision as i32 > CachedTieringDecision::EarlySparkplug as i32 {
                    sfi.set_cached_tiering_decision(CachedTieringDecision::EarlySparkplug);
                }
            }
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(self.p().cast(), heap_object, self.sink.p())
                );
                serializer.serialize(slot_type);
            }
            let sfi =
                cast::<SharedFunctionInfo, HeapObject, _, Tagged<SharedFunctionInfo>>(heap_object.deref_heap_object());
            if restore_bytecode {
                sfi.set_active_bytecode_array(
                    debug_info.debug_bytecode_array(),
                    IsolateForSandbox::from_isolate(self.isolate()),
                );
            }
            if V8_FLAGS.profile_guided_optimization.to_value()
                && cached_tiering_decision as i32 > CachedTieringDecision::EarlySparkplug as i32
            {
                sfi.set_cached_tiering_decision(cached_tiering_decision);
            }
            return;
        } else if is_scope_info(instance_type) {
            // TODO(ishell): define a dedicated instance type for DependentCode and
            // serialize DependentCode objects as an empty_dependent_code instead
            // of customizing ScopeInfo serialization.
            const { assert!(instance_types::DEPENDENT_CODE_TYPE as i32 == instance_types::WEAK_ARRAY_LIST_TYPE as i32) };
            let scope_info = cast::<ScopeInfo, HeapObject, _, Handle_2<ScopeInfo>>(heap_object);
            let mut dependent_code = <DirectHandle<DependentCode>>::new();
            let mut restore_dependent_code = false;
            if scope_info.sloppy_eval_can_extend_vars() {
                // If |scope_info| has a dependent code field, serialize it as an empty
                // dependent code in order to avoid accidental serialization of optimized
                // code.
                let empty_dependent_code =
                    DependentCode::empty_dependent_code(Ptr::to(&mut ReadOnlyRoots::from_isolate(self.isolate())));
                if scope_info.dependent_code().base.base.ne(empty_dependent_code.base.base) {
                    dependent_code = direct_handle_tagged::<DependentCode, _, Handle_2<DependentCode>>(
                        scope_info.dependent_code(),
                        self.isolate(),
                    );
                    restore_dependent_code = true;
                    scope_info.set_dependent_code(empty_dependent_code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            }
            {
                rt::scoped!(
                    SerializerObjectSerializer,
                    serializer = SerializerObjectSerializer::new(
                        self.p().cast(),
                        Handle_2::from_handle(scope_info),
                        self.sink.p()
                    )
                );
                serializer.serialize(slot_type);
            }
            if restore_dependent_code {
                scope_info.set_dependent_code(dependent_code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            return;
        }
        // Object has not yet been serialized.  Serialize it here.
        rt::scoped!(
            SerializerObjectSerializer,
            serializer = SerializerObjectSerializer::new(self.p().cast(), heap_object, self.sink.p())
        );
        serializer.serialize(slot_type);
    }
}

/// NOTE(mmarchini): when v8_flags.interpreted_frames_native_stack is on, we want
/// to create duplicates of InterpreterEntryTrampoline for the deserialized
/// functions, otherwise we'll call the builtin IET for those functions (which
/// is not what a user of this flag wants).
pub unsafe fn create_interpreter_data_for_deserialized_code(
    isolate: Ptr<Isolate>,
    result_sfi: DirectHandle<SharedFunctionInfo>,
    log_code_creation: bool,
) {
    rt::dcheck!(!log_code_creation || isolate.needs_source_positions());
    let script = <DirectHandle<Script>>::with_object(
        cast::<Script, HeapObject, _, Tagged<Script>>(result_sfi.script()),
        isolate,
    );
    if log_code_creation {
        Script::init_line_ends(isolate, script);
    }
    let mut name =
        <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string());
    if is_string(script.name()) {
        name = cast::<String, Object, _, Tagged<String>>(script.name());
    }
    let name_handle = <DirectHandle<String>>::with_object(name, isolate);
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut shared_info = iter.next();
    while !shared_info.base.is_null() {
        'next: {
            let is_compiled = IsCompiledScope::with_shared(shared_info, isolate);
            if !is_compiled.is_compiled() {
                break 'next;
            }
            // DCHECK(shared_info->has_bytecode_array());
            let sfi = <DirectHandle<SharedFunctionInfo>>::with_object(shared_info, isolate);
            let bytecode = <DirectHandle<BytecodeArray>>::with_object(sfi.get_bytecode_array_isolate(isolate), isolate);
            let code = Builtins::CreateInterpreterEntryTrampolineForProfiling(isolate);
            let interpreter_data = isolate.factory().new_interpreter_data(bytecode, code);
            if sfi.has_baseline_code() {
                sfi.baseline_code(ACQUIRE_LOAD).set_bytecode_or_interpreter_data(
                    TaggedUnion::from_tagged(interpreter_data.deref()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
            } else {
                sfi.set_interpreter_data(isolate, interpreter_data.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            }
            if !log_code_creation {
                break 'next;
            }
            let abstract_code = cast::<AbstractCode, Code, _, DirectHandle<AbstractCode>>(code);
            let mut info = ScriptPositionInfo::new();
            Script::get_position_info_script(script, sfi.start_position(), info.p(), OffsetFlag::WithOffset);
            let line_num = info.line_start.wrapping_add(1);
            let column_num = info.line_end.wrapping_add(1);
            isolate.logger().code_create_event_shared_function_info_with_line(
                CodeTag::Function,
                abstract_code,
                sfi,
                <DirectHandle<Name>>::from_direct_handle(name_handle),
                line_num,
                column_num,
            );
        }
        shared_info = iter.next();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StressOffThreadDeserializeThread {
    pub base: ParkingThread,
    pub isolate: Ptr<Isolate>,
    pub cached_data: Ptr<AlignedCachedData>,
    pub off_thread_data: OffThreadDeserializeData,
}

rt::derives!(StressOffThreadDeserializeThread, base: ParkingThread);

impl StressOffThreadDeserializeThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.off_thread_data.destroy();
        ParkingThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, cached_data: Ptr<AlignedCachedData>) {
        ParkingThread::construct(
            self,
            Ptr::to(&mut ThreadOptions::with_name(c"StressOffThreadDeserializeThread".p(), 2 * MB)),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRESS_OFF_THREAD_DESERIALIZE_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().cached_data = cached_data;
        self.m().off_thread_data = OffThreadDeserializeData::new();
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_isolate = LocalIsolate::construct(
                self.isolate,
                ThreadKind::Background,
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::new(local_isolate));
        rt::object!(handle_scope = LocalHandleScope::construct(local_isolate));
        CodeSerializer::start_deserialize_off_thread(local_isolate, self.cached_data, self.off_thread_data.p());
    }

    #[inline]
    pub unsafe fn finalize(
        &self,
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        CodeSerializer::finish_off_thread_deserialize(
            isolate,
            self.off_thread_data.p(),
            self.cached_data,
            source,
            script_details,
            Ptr::null(),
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
    unsafe fn destroy(this: *mut StressOffThreadDeserializeThread) { StressOffThreadDeserializeThread::destroy(&*this) }
}

pub static STRESS_OFF_THREAD_DESERIALIZE_THREAD_VTABLE: rt::Const<(
    rt::VTable<StressOffThreadDeserializeThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StressOffThreadDeserializeThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn finalize_deserialization(
    isolate: Ptr<Isolate>,
    result: DirectHandle<SharedFunctionInfo>,
    timer: Ptr<ElapsedTimer>,
    script_details: Ptr<ScriptDetails>,
) {
    // Devtools can report time in this function as profiler overhead, since none
    // of the following tasks would need to happen normally.
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC413.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
            .dyn_get_category_group_enabled(c"disabled-by-default-v8.compile".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC413.p().raw(),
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
            c"V8.FinalizeDeserialization".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
        );
        trace_event_unique_tracer.initialize(
            trace_event_unique_category_group_enabled,
            c"V8.FinalizeDeserialization".p(),
            h,
        );
    }
    let log_code_creation = isolate.is_logging_code_creation();
    if isolate.interpreted_frames_native_stack() {
        create_interpreter_data_for_deserialized_code(isolate, result, log_code_creation);
    }
    let script =
        <DirectHandle<Script>>::with_object(cast::<Script, HeapObject, _, Tagged<Script>>(result.script()), isolate);
    // Reset the script details, including host-defined options.
    let mut no_gc = DisallowGarbageCollection::new();
    set_script_fields_from_details(isolate, script.deref(), script_details, no_gc.p());
    let needs_source_positions = isolate.needs_source_positions();
    if !log_code_creation && !needs_source_positions {
        return;
    }
    if needs_source_positions {
        Script::init_line_ends(isolate, script);
    }
    let name = <DirectHandle<String>>::with_object(
        if is_string(script.name()) {
            cast::<String, Object, _, Tagged<String>>(script.name())
        } else {
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string())
        },
        isolate,
    );
    if V8_FLAGS.log_function_events.to_value() {
        if V8_FLAGS.log.to_value() {
            isolate.v8_file_logger().function_event(
                c"deserialize".p(),
                script.id(),
                timer.elapsed().in_milliseconds_f(),
                result.start_position(),
                result.end_position(),
                name.deref(),
            );
        }
    }
    rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script.deref()));
    let mut info = iter.next();
    while !info.base.is_null() {
        'next: {
            if !info.is_compiled() {
                break 'next;
            }
            let shared_info = <DirectHandle<SharedFunctionInfo>>::with_object(info, isolate);
            if needs_source_positions {
                SharedFunctionInfo::ensure_source_positions_available(isolate, shared_info);
            }
            let mut pos_info = ScriptPositionInfo::new();
            Script::get_position_info_script(
                script,
                shared_info.start_position(),
                pos_info.p(),
                OffsetFlag::WithOffset,
            );
            let line_num = pos_info.line.wrapping_add(1);
            let column_num = pos_info.column.wrapping_add(1);
            isolate.logger().code_create_event_shared_function_info_with_line(
                if shared_info.is_toplevel() { CodeTag::Script } else { CodeTag::Function },
                direct_handle_tagged::<AbstractCode, _, Handle_2<AbstractCode>>(
                    shared_info.abstract_code(isolate),
                    isolate,
                ),
                shared_info,
                <DirectHandle<Name>>::from_direct_handle(name),
                line_num,
                column_num,
            );
        }
        info = iter.next();
    }
}

/// Devtools can report time in this function as profiler overhead, since none
/// of the following tasks would need to happen normally.
pub static TRACE_EVENT_UNIQUE_ATOMIC413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn baseline_batch_compile_if_sparkplug_compiled(isolate: Ptr<Isolate>, script: Tagged<Script>) {
    // Here is main thread, we trigger early baseline compilation only in
    // concurrent sparkplug and baseline batch compilation mode which consumes
    // little main thread execution time.
    if V8_FLAGS.concurrent_sparkplug.to_value() && V8_FLAGS.baseline_batch_compilation.to_value() {
        rt::local!(iter = SharedFunctionInfoScriptIterator::construct_with_isolate(isolate, script));
        let mut info = iter.next();
        while !info.base.is_null() {
            if !matches!(info.cached_tiering_decision(), CachedTieringDecision::Pending)
                && can_compile_with_baseline(isolate, info)
            {
                isolate.baseline_batch_compiler().enqueue_sfi(info);
            }
            info = iter.next();
        }
    }
}

pub unsafe fn to_string(result: CompatibilityCheckResult) -> Ptr<i8> {
    match result {
        CompatibilityCheckResult::Success => c"success".p(),
        CompatibilityCheckResult::MagicNumberMismatch => c"magic number mismatch".p(),
        CompatibilityCheckResult::VersionMismatch => c"version mismatch".p(),
        CompatibilityCheckResult::SourceMismatch => c"source mismatch".p(),
        CompatibilityCheckResult::FlagsMismatch => c"flags mismatch".p(),
        CompatibilityCheckResult::ChecksumMismatch => c"checksum mismatch".p(),
        CompatibilityCheckResult::InvalidHeader => c"invalid header".p(),
        CompatibilityCheckResult::LengthMismatch => c"length mismatch".p(),
        CompatibilityCheckResult::ReadOnlySnapshotChecksumMismatch => c"read-only snapshot checksum mismatch".p(),
    }
}

impl CodeSerializer {
    pub unsafe fn deserialize(
        isolate: Ptr<Isolate>,
        cached_data: Ptr<AlignedCachedData>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
        maybe_cached_script: MaybeDirectHandle<Script>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        if V8_FLAGS.stress_background_compile.to_value() {
            rt::object!(thread = StressOffThreadDeserializeThread::construct(isolate, cached_data));
            check!(thread.start(), c"thread.Start()");
            thread.parked_join_local_isolate(isolate.main_thread_local_isolate());
            return thread.finalize(isolate, source, script_details);
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() || V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        let mut wrapped_arguments = <DirectHandle<FixedArray>>::new();
        if !script_details.wrapped_arguments.is_null() {
            wrapped_arguments =
                <DirectHandle<FixedArray>>::from_handle(script_details.wrapped_arguments.to_handle_checked());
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
                            script_details.origin_options,
                            isolate
                        )
                    );
                    *v
                },
                sanity_check_result.p()
            )
        );
        if !matches!(sanity_check_result, CompatibilityCheckResult::Success) {
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Cached code failed check: %s]\n".p(), rt::va!(to_string(sanity_check_result)));
            }
            rt::dcheck!(cached_data.rejected());
            isolate.counters().code_cache_reject_reason().add_sample(sanity_check_result as i32);
            return MaybeDirectHandle::new();
        }
        if scd.is_empty() {
            return MaybeDirectHandle::new();
        }
        // Deserialize.
        let maybe_result = ObjectDeserializer::deserialize_shared_function_info(isolate, scd, source);
        let mut result = <DirectHandle<SharedFunctionInfo>>::new();
        if !maybe_result.to_handle(result.p()) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Deserializing failed]\n".p(), rt::va!());
            }
            return MaybeDirectHandle::new();
        }
        // Check whether the newly deserialized data should be merged into an
        // existing Script from the Isolate compilation cache. If so, perform
        // the merge in a single-threaded manner since this deserialization was
        // single-threaded.
        let mut cached_script = <DirectHandle<Script>>::new();
        if maybe_cached_script.to_handle(cached_script.p()) {
            rt::object!(merge = BackgroundMergeTask::construct());
            merge.set_up_on_main_thread(isolate, cached_script);
            check!(merge.has_pending_background_work(), c"merge.HasPendingBackgroundWork()");
            let new_script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(result.script()),
                isolate,
            );
            merge.begin_merge_in_background(isolate.as_local_isolate(), new_script);
            check!(merge.has_pending_foreground_work(), c"merge.HasPendingForegroundWork()");
            result = <DirectHandle<SharedFunctionInfo>>::from_handle(
                merge.complete_merge_in_foreground(isolate, new_script),
            );
        }
        let script = cast::<Script, HeapObject, _, Tagged<Script>>(result.script());
        script.set_deserialized(true);
        baseline_batch_compile_if_sparkplug_compiled(isolate, script);
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let length = cached_data.length();
            printf(c"[Deserializing from %d bytes took %0.3f ms]\n".p(), rt::va!(length, ms));
        }
        finalize_deserialization(isolate, result, timer.p(), script_details);
        MaybeDirectHandle::from_direct_handle(
            scope.close_and_escape_direct_handle::<_, _, Tagged<SharedFunctionInfo>>(result),
        )
    }
}

impl OffThreadDeserializeData {
    pub unsafe fn get_only_script(&self, heap: Ptr<LocalHeap>) -> DirectHandle<Script> {
        rt::scoped!(unique_ptr<PersistentHandles, default_delete<PersistentHandles>>, previous_persistent_handles = heap.detach_persistent_handles());
        heap.attach_persistent_handles(unique_ptr::new_move(self.persistent_handles.p()));
        // DCHECK_EQ(scripts.size(), 1);
        // Make a non-persistent handle to return.
        let script = direct_handle_tagged_local_heap((*self.scripts.index_mut(0)).deref(), heap);
        // DCHECK_EQ(*script, maybe_result.to_handle_checked()->script());
        self.persistent_handles.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(heap.detach_persistent_handles()).0));
        if previous_persistent_handles.to_bool() {
            heap.attach_persistent_handles(unique_ptr::new_move(previous_persistent_handles.p()));
        }
        script
    }
}

impl CodeSerializer {
    pub unsafe fn start_deserialize_off_thread(
        local_isolate: Ptr<LocalIsolate>,
        cached_data: Ptr<AlignedCachedData>,
        data: Ptr<OffThreadDeserializeData>,
    ) {
        // DCHECK(!local_isolate->heap()->HasPersistentHandles());
        rt::object!(
            scd = SerializedCodeData::from_cached_data_without_source(
                local_isolate,
                cached_data,
                data.sanity_check_result.p()
            )
        );
        if !matches!(data.sanity_check_result, CompatibilityCheckResult::Success) {
            // Exit early but don't report yet, we'll re-check this when finishing on
            // the main thread
            rt::dcheck!(cached_data.rejected());
            return;
        }
        if scd.is_empty() {
            return;
        }
        let local_maybe_result =
            OffThreadObjectDeserializer::deserialize_shared_function_info(local_isolate, scd, data.scripts.p());
        data.m().maybe_result =
            local_isolate.heap_mut().new_persistent_maybe_handle_shared_function_info(local_maybe_result);
        data.persistent_handles.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(local_isolate.heap_mut().detach_persistent_handles()).0,
        ));
    }

    pub unsafe fn notify_source_text_available(
        isolate: Ptr<Isolate>,
        data: Ptr<OffThreadDeserializeData>,
        cached_data: Ptr<AlignedCachedData>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
    ) -> bool {
        let _scope = rt::scoped(HandleScope::new(isolate));
        // Only check the source hash against the immutable cached_data header and
        // write the main-thread-only data->source_sanity_check_result field here. Do
        // not read/write data->sanity_check_result or mutate cached_data->reject(),
        // as start_deserialize_off_thread may still be running concurrently on a
        // background thread. Full rejection and histogram reporting happen in
        // finish_off_thread_deserialize.
        rt::object!(scd = SerializedCodeData::construct(cached_data));
        let sanity_check_result = scd.sanity_check_just_source_isolate(isolate, source, script_details);
        data.m().source_sanity_check_result = optional_2::from_value_2(sanity_check_result);
        matches!(sanity_check_result, CompatibilityCheckResult::Success)
    }

    pub unsafe fn finish_off_thread_deserialize(
        isolate: Ptr<Isolate>,
        data: Ptr<OffThreadDeserializeData>,
        cached_data: Ptr<AlignedCachedData>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
        background_merge_task: Ptr<BackgroundMergeTask>,
    ) -> MaybeDirectHandle<SharedFunctionInfo> {
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() || V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        rt::scoped!(HandleScope, scope = HandleScope::new(isolate));
        // Do a source sanity check now that we have the source. It's important for
        // from_partially_sanity_checked_cached_data call that the sanity_check_result
        // holds the result of the off-thread sanity check.
        let mut sanity_check_result = data.sanity_check_result;
        rt::object!(
            scd = SerializedCodeData::from_partially_sanity_checked_cached_data(
                isolate,
                cached_data,
                data,
                source,
                script_details,
                sanity_check_result.p()
            )
        );
        if !matches!(sanity_check_result, CompatibilityCheckResult::Success) {
            // The only case where the deserialization result could exist despite a
            // check failure is on a source mismatch, since we can't test for this
            // off-thread.
            rt::dcheck!(
                !!data.maybe_result.base.is_null()
                    || matches!(sanity_check_result, CompatibilityCheckResult::SourceMismatch)
            );
            // The only kind of sanity check we can't test for off-thread is a source
            // mismatch.
            rt::dcheck!(
                !(sanity_check_result != data.sanity_check_result)
                    || matches!(sanity_check_result, CompatibilityCheckResult::SourceMismatch)
            );
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Cached code failed check: %s]\n".p(), rt::va!(to_string(sanity_check_result)));
            }
            rt::dcheck!(cached_data.rejected());
            isolate.counters().code_cache_reject_reason().add_sample(sanity_check_result as i32);
            return MaybeDirectHandle::new();
        }
        let mut result = Handle_2::<SharedFunctionInfo>::new();
        if !data.maybe_result.to_handle(result.p()) {
            // Deserializing may fail if the reservations cannot be fulfilled.
            if V8_FLAGS.profile_deserialization.to_value() {
                printf(c"[Off-thread deserializing failed]\n".p(), rt::va!());
            }
            return MaybeDirectHandle::new();
        }
        // Change the result persistent handle into a regular handle.
        // DCHECK(data.persistent_handles->Contains(result.location()));
        result = handle::<_, Handle_2<SharedFunctionInfo>>(result.deref(), isolate);
        if !background_merge_task.is_null() && background_merge_task.has_pending_foreground_work() {
            // DCHECK_EQ(data.scripts.size(), 1);
            let new_script = <DirectHandle<Script>>::from_handle(*data.scripts.index_mut(0));
            result = background_merge_task.complete_merge_in_foreground(isolate, new_script);
        // DCHECK(Object::strict_equals(Cast<Script>(result->script())->source(), *source));
        // DCHECK(isolate->factory()->script_list()->Contains(MakeWeak(result->script())));
        } else {
            let result_script = <DirectHandle<Script>>::with_object(
                cast::<Script, HeapObject, _, Tagged<Script>>(result.script()),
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
                HeapLayout::in_read_only_space(result_script.source().base),
                c"HeapLayout::InReadOnlySpace(result_script->source())"
            );
            Script::set_source_isolate(isolate, result_script, source);
            // Fix up the script list to include the newly deserialized script.
            let mut list = isolate.factory().script_list();
            for script in rt::values(data.scripts.begin_mut().__i, data.scripts.end_mut().__i) {
                script.set_deserialized(true);
                baseline_batch_compile_if_sparkplug_compiled(isolate, script.deref());
                // DCHECK(data.persistent_handles->Contains(script.location()));
                list = WeakArrayList::add_to_end(
                    isolate,
                    list,
                    MaybeObjectDirectHandle::weak(DirectHandle::from_handle_script(script)),
                );
            }
            isolate.heap_mut().set_root_script_list(TaggedObject::from_tagged_impl(list.deref().base.base));
        }
        if V8_FLAGS.profile_deserialization.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let length = cached_data.length();
            printf(c"[Finishing off-thread deserialize from %d bytes took %0.3f ms]\n".p(), rt::va!(length, ms));
        }
        finalize_deserialization(isolate, DirectHandle::from_handle(result), timer.p(), script_details);
        rt::dcheck!(background_merge_task.is_null() || !background_merge_task.has_pending_foreground_work());
        MaybeDirectHandle::from_handle::<SharedFunctionInfo, _>(scope.close_and_escape(result))
    }
}

impl SerializedCodeData {
    /// Used when producing. The trusted section starts with the external
    /// references.
    pub unsafe fn construct_with_untrusted_payload(
        &self,
        untrusted_payload: Ptr<vector<u8, allocator<u8>>>,
        external_references_payload: Ptr<vector<u8, allocator<u8>>>,
        trusted_payload: Ptr<vector<u8, allocator<u8>>>,
        cs: Ptr<CodeSerializer>,
    ) {
        let made = SerializedData::new();
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        self.m().vptr = Ptr::new(rt::table!(SERIALIZED_CODE_DATA_VTABLE));
        // Allocate backing store and create result data.
        self.allocate_with_payload(Self::HEADER_SIZE, untrusted_payload, external_references_payload, trusted_payload);
        let _cmp = cmp_le_impl_lhs_i32(self.size, MAX_INT);
        rt::check!(_cmp, v8_fatal, c"size_ <= kMaxInt");
        // DCHECK(is_aligned(size, POINTER_ALIGNMENT));
        // DCHECK(is_aligned(get_header_value(TRUSTED_PAYLOAD_LENGTH_OFFSET), POINTER_ALIGNMENT));
        // Set header values.
        self.set_header_value(Self::VERSION_HASH_OFFSET, Version::hash());
        self.set_header_source_hash(Ptr::to(&mut cs.source_hash()));
        self.set_header_value(Self::FLAG_HASH_OFFSET, FlagList::hash());
        self.set_header_value(
            Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET,
            Snapshot::extract_read_only_snapshot_checksum(cs.isolate().snapshot_blob()),
        );
        // Zero out any padding in the header.
        const { assert!(Self::UNALIGNED_HEADER_SIZE <= Self::HEADER_SIZE) };
        fill_n(
            self.data.offset(Self::UNALIGNED_HEADER_SIZE as isize),
            Self::HEADER_SIZE - Self::UNALIGNED_HEADER_SIZE,
            Ptr::to(&mut 0),
        );
        let checksum: u32 = if V8_FLAGS.verify_snapshot_checksum.to_value() {
            snapshot_utils::checksum(self.checksummed_content())
        } else {
            0
        };
        self.set_header_value(Self::CHECKSUM_OFFSET, checksum);
    }

    pub unsafe fn sanity_check(
        &self,
        expected_ro_snapshot_checksum: u32,
        expected_source_hash: SourceHash,
    ) -> CompatibilityCheckResult {
        let result = self.sanity_check_without_source(expected_ro_snapshot_checksum);
        if !matches!(result, CompatibilityCheckResult::Success) {
            return result;
        }
        self.sanity_check_just_source(expected_source_hash)
    }

    pub unsafe fn sanity_check_just_source_isolate(
        &self,
        isolate: Ptr<Isolate>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
    ) -> CompatibilityCheckResult {
        let mut wrapped_arguments = <DirectHandle<FixedArray>>::new();
        if !script_details.wrapped_arguments.is_null() {
            wrapped_arguments =
                <DirectHandle<FixedArray>>::from_handle(script_details.wrapped_arguments.to_handle_checked());
        }
        self.sanity_check_just_source({
            rt::local!(
                v = SourceHash::construct_with_source(
                    source,
                    wrapped_arguments,
                    script_details.origin_options,
                    isolate
                )
            );
            *v
        })
    }

    pub unsafe fn sanity_check_just_source(&self, expected_source_hash: SourceHash) -> CompatibilityCheckResult {
        if self.size < Self::HEADER_SIZE {
            return CompatibilityCheckResult::InvalidHeader;
        }
        let source_hash = self.get_header_source_hash();
        if source_hash.ne(expected_source_hash.p()) {
            return CompatibilityCheckResult::SourceMismatch;
        }
        CompatibilityCheckResult::Success
    }

    pub unsafe fn sanity_check_without_source(&self, expected_ro_snapshot_checksum: u32) -> CompatibilityCheckResult {
        if self.size < Self::HEADER_SIZE {
            return CompatibilityCheckResult::InvalidHeader;
        }
        let magic_number = self.get_magic_number();
        if magic_number != SerializedData::MAGIC_NUMBER {
            return CompatibilityCheckResult::MagicNumberMismatch;
        }
        let version_hash = self.get_header_value(Self::VERSION_HASH_OFFSET);
        if version_hash != Version::hash() {
            return CompatibilityCheckResult::VersionMismatch;
        }
        let flags_hash = self.get_header_value(Self::FLAG_HASH_OFFSET);
        if flags_hash != FlagList::hash() {
            return CompatibilityCheckResult::FlagsMismatch;
        }
        let ro_snapshot_checksum = self.get_header_value(Self::READ_ONLY_SNAPSHOT_CHECKSUM_OFFSET);
        if ro_snapshot_checksum != expected_ro_snapshot_checksum {
            return CompatibilityCheckResult::ReadOnlySnapshotChecksumMismatch;
        }
        let payload_length = self.get_header_value(SerializedData::PAYLOAD_LENGTH_OFFSET);
        let max_payload_length = self.size.wrapping_sub(Self::HEADER_SIZE);
        if payload_length > max_payload_length {
            return CompatibilityCheckResult::LengthMismatch;
        }
        if self.get_header_value(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET) > payload_length {
            return CompatibilityCheckResult::LengthMismatch;
        }
        if V8_FLAGS.verify_snapshot_checksum.to_value() {
            let checksum = self.get_header_value(Self::CHECKSUM_OFFSET);
            if snapshot_utils::checksum(self.checksummed_content()) != checksum {
                return CompatibilityCheckResult::ChecksumMismatch;
            }
        }
        CompatibilityCheckResult::Success
    }

    pub unsafe fn set_header_source_hash(&self, hash: Ptr<SourceHash>) {
        rt::memcpy_inline(
            self.data.offset(Self::SOURCE_HASH_OFFSET as isize).cast::<rt::c_void>(),
            hash.data().cast::<rt::c_void>(),
            SourceHash::SIZE as usize,
        );
    }

    pub unsafe fn get_header_source_hash(&self) -> SourceHash {
        rt::local!(v = SourceHash::construct(self.data.offset(Self::SOURCE_HASH_OFFSET as isize)));
        *v
    }
}

pub unsafe fn hash_string(ctx: Ptr<sha256_state_st>, isolate: Ptr<Isolate>, mut string: DirectHandle<String>) {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    let mut length = string.length();
    sha256_update(ctx.raw(), length.p().raw() as *const rt::c_void, size_of::<u32>());
    rt::scoped!(SharedStringAccessGuardIfNeeded, access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate));
    rt::local!(FlatContent, mut flat = string.get_flat_content_with_access_guard(no_gc.p(), access_guard.p()));
    if flat.is_one_byte() {
        let chars = flat.to_one_byte_vector();
        sha256_update(ctx.raw(), chars.begin().raw() as *const rt::c_void, chars.length() as usize);
    } else {
        rt::dcheck!(flat.is_two_byte());
        let chars = flat.to_uc16_vector();
        sha256_update(
            ctx.raw(),
            chars.begin().raw() as *const rt::c_void,
            (chars.length() as usize).wrapping_mul(size_of::<u16>()),
        );
    }
}

impl SourceHash {
    pub unsafe fn construct_with_source(
        &self,
        source: DirectHandle<String>,
        wrapped_arguments: DirectHandle<FixedArray>,
        origin_options: ScriptOriginOptions,
        isolate: Ptr<Isolate>,
    ) {
        if V8_FLAGS.code_cache_source_hash_sha256.to_value() {
            rt::local!(ctx, sha256_state_st);
            sha256_init(ctx.raw());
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
            sha256_update(ctx.raw(), flags.p().raw() as *const rt::c_void, size_of::<u8>());
            // For compile_function, wrapped_arguments holds the parameter names (while
            // source only holds the function body). Hash the argument count and each
            // length-prefixed parameter string so parameter changes invalidate the
            // cache.
            if !wrapped_arguments.is_null() {
                let mut argc = *Ptr::to(&mut wrapped_arguments.ulength()).value_move();
                sha256_update(ctx.raw(), argc.p().raw() as *const rt::c_void, size_of::<u32>());
                let mut i: u32 = 0;
                while i < argc {
                    let arg = <DirectHandle<String>>::with_object(
                        cast::<String, Object, _, Tagged<String>>(wrapped_arguments.get(i)),
                        isolate,
                    );
                    hash_string(ctx, isolate, arg);
                    i += 1;
                }
            }
            hash_string(ctx, isolate, source);
            sha256_final(self.data.data_mut().raw(), ctx.raw());
        } else {
            self.data.fill(Ptr::to(&mut 0));
            const {
                assert!(
                    String::MAX_LENGTH <= BitField::<u32, 0, 29, u32>::MAX,
                    "String length must fit into a LengthField"
                )
            };
            let mut hash: u32 = 0;
            hash = BitField::<u32, 0, 29, u32>::update::<
                { BitField::<u32, 0, 29, u32>::MASK_U32 },
                { BitField::<u32, 0, 29, u32>::MAX },
                { BIT_FIELD_SHIFT_0 },
            >(hash, source.length());
            hash = <BitField<bool, 29, 1>>::update::<{ <BitField<bool, 29, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_29 }>(
                hash,
                !wrapped_arguments.is_null(),
            );
            hash = <BitField<bool, 30, 1>>::update::<{ <BitField<bool, 30, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_30 }>(
                hash,
                origin_options.is_module(),
            );
            write_little_endian_value(self.data.data_mut().raw() as usize, hash);
        }
    }
}

impl SerializedCodeData {
    /// Return ScriptData object and relinquish ownership over it to the caller.
    pub unsafe fn get_script_data(&self) -> Ptr<AlignedCachedData> {
        rt::dcheck!(self.owns_data);
        let result = rt::operator_new(size_of::<AlignedCachedData>()).cast::<AlignedCachedData>();
        result.construct(self.data, self.size as i32);
        result.acquire_data_ownership();
        self.m().owns_data = false;
        self.m().data = Ptr::null();
        result
    }

    pub unsafe fn untrusted_payload(&self) -> Vector<u8> {
        let trusted_length = self.get_header_value(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET);
        let payload = self.data.offset(Self::HEADER_SIZE as isize).offset(trusted_length as isize);
        rt::dcheck!(is_aligned_isize_isize(payload.raw() as usize as isize, POINTER_ALIGNMENT));
        let length = self.get_header_value(SerializedData::PAYLOAD_LENGTH_OFFSET).wrapping_sub(trusted_length);
        rt::dcheck!(self.data.offset(self.size as isize) == payload.offset(length as isize));
        Vector::with_data(payload, length as usize)
    }

    pub unsafe fn trusted_payload(&self) -> Vector<u8> {
        let payload = self.data.offset(Self::HEADER_SIZE as isize);
        rt::dcheck!(is_aligned_isize_isize(payload.raw() as usize as isize, POINTER_ALIGNMENT));
        let length = self.get_header_value(SerializedData::TRUSTED_PAYLOAD_LENGTH_OFFSET);
        Vector::with_data(payload, length as usize)
    }
}

impl CodeSerializer {
    /// For %GetCodeCache and %ConsumeCodeCache. Returns the untrusted section of
    /// `cache`.
    pub unsafe fn untrusted_payload_for_testing(cache: Vector<u8>) -> Vector<u8> {
        rt::scoped(SerializedCodeData::new(cache.begin(), checked_cast_i32_usize(cache.size()))).0.untrusted_payload()
    }

    /// Returns `header_and_trusted_section`, followed by `untrusted` and padding,
    /// with the payload length updated.
    pub unsafe fn with_untrusted_payload_for_testing(
        ret: Ptr<vector<u8, allocator<u8>>>,
        header_and_trusted_section: Vector<u8>,
        untrusted: Vector<u8>,
    ) {
        *ret.m() = vector::with_first_first(header_and_trusted_section.begin(), header_and_trusted_section.end());
        let _result = rt::guard(ret);
        ret.insert_copy_with_last_str(__wrap_iter::from_ptr(ret.end_mut()), untrusted.begin(), untrusted.end());
        // Pad like Serializer::pad: get_uint30 always reads 4 bytes, so a stream
        // needs 3 bytes after its last operand even if it is already aligned.
        ret.insert_str_usize(
            __wrap_iter::from_ptr(ret.end_mut()),
            size_of::<i32>() - 1,
            Ptr::to(&mut SerializerDeserializer::NOP),
        );
        while !is_aligned_usize_isize(ret.size(), POINTER_ALIGNMENT) {
            ret.push_back_move(SerializerDeserializer::NOP);
        }
        rt::scoped!(
            SerializedCodeData,
            scd = SerializedCodeData::new(ret.data_mut(), checked_cast_i32_usize(ret.size()))
        );
        scd.set_header_value(
            SerializedData::PAYLOAD_LENGTH_OFFSET,
            checked_cast_u32_usize(ret.size().wrapping_sub(SerializedCodeData::HEADER_SIZE as usize)),
        );
        core::mem::forget(_result);
    }
}

impl SerializedCodeData {
    pub unsafe fn construct(&self, data: Ptr<AlignedCachedData>) {
        let made = SerializedData::with_data(data.data(), data.length());
        rt::copy_bytes(
            self.p().cast::<u8>(),
            made.p().cast::<u8>(),
            offset_of!(SerializedData, owns_data) + size_of::<bool>(),
        );
        self.m().vptr = Ptr::new(rt::table!(SERIALIZED_CODE_DATA_VTABLE));
    }

    /// Used when consuming.
    pub unsafe fn from_cached_data(
        ret: Ptr<Self>,
        isolate: Ptr<Isolate>,
        cached_data: Ptr<AlignedCachedData>,
        expected_source_hash: SourceHash,
        rejection_result: Ptr<CompatibilityCheckResult>,
    ) {
        rt::object!(scd = Self::construct(cached_data));
        *rejection_result.m() = scd
            .sanity_check(Snapshot::extract_read_only_snapshot_checksum(isolate.snapshot_blob()), expected_source_hash);
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            cached_data.reject();
            *ret.m() = Self::new(Ptr::null(), 0);
            return;
        }
        *ret.m() = Self::new_move(scd);
    }

    /// For cached data which is consumed before the source is available (e.g.
    /// off-thread).
    pub unsafe fn from_cached_data_without_source(
        ret: Ptr<Self>,
        local_isolate: Ptr<LocalIsolate>,
        cached_data: Ptr<AlignedCachedData>,
        rejection_result: Ptr<CompatibilityCheckResult>,
    ) {
        rt::object!(scd = Self::construct(cached_data));
        *rejection_result.m() = scd
            .sanity_check_without_source(Snapshot::extract_read_only_snapshot_checksum(local_isolate.snapshot_blob()));
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            cached_data.reject();
            *ret.m() = Self::new(Ptr::null(), 0);
            return;
        }
        *ret.m() = Self::new_move(scd);
    }

    /// For cached data which was previously already sanity checked by
    /// from_cached_data_without_source. The rejection result from that call should be
    /// passed into this one.
    pub unsafe fn from_partially_sanity_checked_cached_data(
        ret: Ptr<Self>,
        isolate: Ptr<Isolate>,
        cached_data: Ptr<AlignedCachedData>,
        data: Ptr<OffThreadDeserializeData>,
        source: DirectHandle<String>,
        script_details: Ptr<ScriptDetails>,
        rejection_result: Ptr<CompatibilityCheckResult>,
    ) {
        // The previous call to from_cached_data_without_source may have already rejected
        // the cached data, so reuse the previous rejection result if it's not a
        // success.
        *rejection_result.m() = data.sanity_check_result;
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            // from_cached_data_without_source doesn't check the source, so there can't be
            // a source mismatch.
            rt::dcheck!(!matches!(*rejection_result, CompatibilityCheckResult::SourceMismatch));
            cached_data.reject();
            *ret.m() = Self::new(Ptr::null(), 0);
            return;
        }
        rt::object!(scd = Self::construct(cached_data));
        if data.source_sanity_check_result.has_value() {
            // DCHECK_EQ(*data.source_sanity_check_result, scd.sanity_check_just_source(isolate, source, script_details));
            *rejection_result.m() = *data.source_sanity_check_result.deref();
        } else {
            *rejection_result.m() = scd.sanity_check_just_source_isolate(isolate, source, script_details);
        }
        if !matches!(*rejection_result, CompatibilityCheckResult::Success) {
            // This check only checks the source, so the only possible failure is a
            // source mismatch.
            rt::dcheck!(matches!(*rejection_result, CompatibilityCheckResult::SourceMismatch));
            cached_data.reject();
            *ret.m() = Self::new(Ptr::null(), 0);
            return;
        }
        *ret.m() = Self::new_move(scd);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/code_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
