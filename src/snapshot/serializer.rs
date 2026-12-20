// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-inl.h, src/snapshot/serializer.cc, src/snapshot/serializer.h

use crate::imports::stdout;
use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, EXTERNAL_STRING_RESOURCE_DATA_TAG, ExternalPointerTag,
    NULL_CPP_HEAP_POINTER_STATIC, NULL_EXTERNAL_POINTER_STATIC,
};
use crate::include::v8_maybe::{Maybe, just, nothing_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{ConstructWithIsolate, Delete, allocator, default_delete, make_unique_isolate, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapU32JSDispatchHandle, eq};
use crate::lib::vector::vector;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{
    check, check_4, check_eq, check_le, check_le_2, check_le_4, cmp_eq_impl_i32, cmp_gt_impl, unreachable, v8_fatal,
};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{JSDispatchHandle, ResizableFlag, eq_2};
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::external_reference_encoder::{ExternalReferenceEncoder, ExternalReferenceEncoderValue};
use crate::src::codegen::external_reference_table::ExternalReferenceTable;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, AllocationType, CHAR_SIZE, CPP_HEAP_POINTER_SLOT_SIZE, DeoptimizeKind,
    EXTERNAL_POINTER_SLOT_SIZE, HeapObjectReferenceType, JS_DISPATCH_HANDLE_SIZE, NULL_JS_DISPATCH_HANDLE,
    OBJECT_ALIGNMENT_BITS, POINTER_ALIGNMENT, PtrComprCageBase, SHORT_SIZE, SYSTEM_POINTER_SIZE, TAGGED_SIZE,
    TAGGED_SIZE_LOG2, TRUSTED_POINTER_SIZE, TrustedPointerMode,
};
use crate::src::copies::base::logging::{cmp_eq_impl_snapshot_space, cmp_eq_impl_u32, cmp_ge_impl_i32};
use crate::src::copies::base::macros::{is_aligned_i32_i32, is_aligned_usize_isize, round_up_value_i32};
use crate::src::copies::lib::algorithm::partial_sort;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandleVector;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::visit_object::visit_object_body_map;
use crate::src::logging::code_events::{CodeTag, LogEventListener, Logger};
use crate::src::logging::log::{CodeEventLogger, V8FileLogger};
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, cast, is, trusted_cast, unchecked_cast_heap_object};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, ProtectedMaybeObjectSlot,
    ProtectedPointerSlot,
};
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_code_heap_object, is_exposed_trusted_object, is_external_one_byte_string_heap_object,
    is_external_string_heap_object, is_internalized_string_heap_object, is_js_array_buffer_heap_object,
    is_js_typed_array_heap_object, is_scope_info_heap_object, is_seq_string_heap_object,
    is_shared_function_info_heap_object, is_string, is_thin_string_heap_object,
    is_uncompiled_data_with_preparse_data_and_job, is_uncompiled_data_without_preparse_data_with_job,
};
use crate::src::objects::instance_type::{
    is_accessor_info, is_external_string, is_foreign, is_function_template_info, is_interceptor_info,
    is_js_array_buffer, is_js_external_object, is_js_typed_array, is_native_context, is_script, is_sliced_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::map::{ExtendedMap, Map, is_extended_map_heap_object, is_meta_map_heap_object};
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsCode, Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{InterpreterData, SharedFunctionInfo};
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase,
    TrustedPointerSlot,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ExternalOneByteString, ExternalString, ExternalTwoByteString, FlatContent, InternalizedString, SeqOneByteString,
    SeqString, SeqTwoByteString, String, ThinString,
};
use crate::src::objects::tagged::{
    ReadOnly, Tagged, TaggedHeapObject, TaggedObject, TaggedReadOnly, TaggedSmi, TaggedUnion,
};
use crate::src::objects::tagged_impl::{TaggedImpl, short_print};
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::Union;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::check::{sbxcheck, sbxcheck_ge};
use crate::src::sandbox::cppheap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;
use crate::src::sandbox::external_pointer_table::ExternalPointerTable;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::snapshot::references::{
    NUMBER_OF_SNAPSHOT_SPACES, SerializerReference, SerializerReferenceMap, SnapshotSpace,
};
use crate::src::snapshot::serializer_deserializer::{
    BytecodeValueEncoder, SerializerDeserializer, SerializerDeserializerSlotType, VariableRepeatRootCount,
};
use crate::src::snapshot::snapshot::Snapshot;
use crate::src::snapshot::snapshot_source_sink::SnapshotByteSink;
use crate::src::snapshot::trusted_section_serializer::TrustedSectionSerializer;
use crate::src::utils::address_map::RootIndexMap;
use crate::src::utils::allocation::{delete_array_const, new_array};
use crate::src::utils::identity_map::{
    IdentityMap, IdentityMapDefaultAllocationPolicy, IdentityMapIterator, IteratableScope,
};
use crate::src::utils::memcopy::copy_chars_u16_u8;
use crate::src::utils::utils::{compute_address_hash, printf};
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResource};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::EXTERNAL_POINTER_NULL_TAG, include::v8_internal::NULL_ADDRESS,
    src::base::build_config::REGULAR_PAGE_SIZE, src::common::globals::OBJECT_ALIGNMENT,
    src::objects::heap_object::is_cpp_gc_managed_base_heap_object, src::objects::heap_object::is_embedder_data_array,
    src::objects::heap_object::is_free_space_or_filler, src::objects::heap_object::is_map_heap_object,
    src::objects::heap_object::is_native_context_heap_object, src::objects::heap_object::is_sliced_string_heap_object,
    src::objects::instance_type::is_js_api_wrapper_object_map,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMap {
    pub base: CodeEventLogger,
    pub address_to_name_map: CodeAddressMapNameMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMapNameMap {
    pub impl_: HashMap,
}

impl CodeAddressMapNameMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HashMap::construct(&raw mut (*this).impl_, DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let mut p =
            TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::start(&raw const (*this).impl_.base);
        while !p.is_null() {
            delete_array_const((*p).value as *const i8);
            p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::next(
                &raw const (*this).impl_.base,
                p,
            );
        }
        HashMap::destroy(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, code_address: usize, name: *const i8, name_size: usize) {
        let entry = Self::find_or_create_entry(this, code_address);
        if (*entry).value.is_null() {
            (*entry).value = Self::copy_name(name, name_size) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn lookup(this: *mut Self, code_address: usize) -> *const i8 {
        let entry = Self::find_entry(this, code_address);
        if !entry.is_null() { (*entry).value as *const i8 } else { ptr::null() }
    }

    #[inline]
    pub unsafe fn move_(this: *mut Self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let from_entry = Self::find_entry(this, from);
        rt::dcheck!(!from_entry.is_null());
        let value = (*from_entry).value;
        Self::remove_entry(this, from_entry);
        let to_entry = Self::find_or_create_entry(this, to);
        rt::dcheck!((*to_entry).value.is_null());
        (*to_entry).value = value;
    }

    #[inline]
    pub unsafe fn copy_name(name: *const i8, name_size: usize) -> *mut i8 {
        let result = new_array::<i8>(name_size.wrapping_add(1));
        for i in 0..name_size {
            let mut c = *name.add(i);
            if c == 0 {
                c = b' ' as i8;
            }
            *result.add(i) = c;
        }
        *result.add(name_size) = 0;
        result
    }

    #[inline]
    pub unsafe fn find_or_create_entry(
        this: *mut Self,
        code_address: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &raw mut (*this).impl_.base,
            &(code_address as *mut rt::c_void),
            compute_address_hash(code_address),
        )
    }

    #[inline]
    pub unsafe fn find_entry(
        this: *mut Self,
        code_address: usize,
    ) -> *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void> {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &raw const (*this).impl_.base,
            &(code_address as *mut rt::c_void),
            compute_address_hash(code_address),
        )
    }

    #[inline]
    pub unsafe fn remove_entry(this: *mut Self, entry: *mut TemplateHashMapEntry<*mut rt::c_void, *mut rt::c_void>) {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &raw mut (*this).impl_.base,
            &raw const (*entry).key,
            TemplateHashMapEntry::hash(entry),
        );
    }
}

impl CodeAddressMap {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        CodeEventLogger::construct(this as *mut CodeEventLogger, isolate);
        (*this).base.base.vptr = rt::table!(CODE_ADDRESS_MAP_VTABLE);
        CodeAddressMapNameMap::construct(&raw mut (*this).address_to_name_map);
        check!(
            Logger::add_listener(Isolate::logger(isolate), &raw mut (*this).base.base),
            c"isolate->logger()->AddListener(this)"
        );
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CodeAddressMapVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(CODE_ADDRESS_MAP_VTABLE);
        check!(
            Logger::remove_listener(Isolate::logger((*this).base.isolate), &raw mut (*this).base.base),
            c"isolate_->logger()->RemoveListener(this)"
        );
        CodeAddressMapNameMap::destroy(&raw mut (*this).address_to_name_map);
        CodeEventLogger::destroy(this as *mut CodeEventLogger);
    }

    #[inline]
    pub unsafe fn code_move_event(this: *mut Self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        CodeAddressMapNameMap::move_(&raw mut (*this).address_to_name_map, from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn bytecode_move_event(this: *mut Self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        CodeAddressMapNameMap::move_(&raw mut (*this).address_to_name_map, from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        this: *mut Self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn lookup(this: *mut Self, address: usize) -> *const i8 {
        CodeAddressMapNameMap::lookup(&raw mut (*this).address_to_name_map, address)
    }

    #[inline]
    pub unsafe fn log_recorded_buffer_abstract_code(
        this: *mut Self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: *const i8,
        length: usize,
    ) {
        CodeAddressMapNameMap::insert(&raw mut (*this).address_to_name_map, code.base.address(), name, length);
    }

    #[inline]
    pub unsafe fn log_recorded_buffer(this: *mut Self, code: *const WasmCode, name: *const i8, length: usize) {
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMapVtable {
    pub destroy: unsafe fn(*mut CodeAddressMap),
    pub delete: unsafe fn(*mut CodeAddressMap),
    pub code_create_event: unsafe fn(*mut CodeAddressMap, u8, usize, *const i8),
    pub code_create_event_2: unsafe fn(*mut CodeAddressMap, u8, usize, usize),
    pub code_create_event_3: unsafe fn(*mut CodeAddressMap, u8, usize, usize, usize),
    pub code_create_event_4: unsafe fn(*mut CodeAddressMap, u8, usize, usize, usize, i32, i32),
    pub code_create_event_5:
        unsafe fn(*mut CodeAddressMap, u8, *const WasmCode, ConstVector<i8>, string_view, i32, i32),
    pub callback_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub getter_callback_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub setter_callback_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub regexp_code_create_event: unsafe fn(*mut CodeAddressMap, usize, usize, u32),
    pub code_move_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub bytecode_move_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub shared_function_info_move_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub native_context_move_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub code_moving_gc_event: unsafe fn(*mut CodeAddressMap),
    pub code_disable_opt_event: unsafe fn(*mut CodeAddressMap, usize, usize),
    pub code_deopt_event: unsafe fn(*mut CodeAddressMap, usize, u8, usize, i32),
    pub code_dependency_change_event: unsafe fn(*mut CodeAddressMap, usize, usize, *const i8),
    pub weak_code_clear_event: unsafe fn(*mut CodeAddressMap),
    pub is_listening_to_code_events: unsafe fn(*mut CodeAddressMap) -> bool,
    pub allows_code_compaction: unsafe fn(*mut CodeAddressMap) -> bool,
    pub log_recorded_buffer: unsafe fn(*mut CodeAddressMap, usize, usize, *const i8, usize),
    pub log_recorded_buffer_2: unsafe fn(*mut CodeAddressMap, *const WasmCode, *const i8, usize),
}

pub static CODE_ADDRESS_MAP_VTABLE: rt::Const<(rt::VTable<CodeAddressMapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CodeAddressMapVtable {
        destroy: CodeAddressMap::destroy,
        delete: |p0| unsafe {
            CodeAddressMap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_create_event_name(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_create_event_shared_function_info(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_shared_function_info_with_line(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            CodeEventLogger::code_create_event_wasm_code(
                p0 as *mut CodeEventLogger,
                CodeTag::from_raw(p1),
                p2,
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::getter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            CodeEventLogger::setter_callback_event(p0 as *mut CodeEventLogger, rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::regexp_code_create_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe {
            CodeAddressMap::code_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        bytecode_move_event: |p0, p1, p2| unsafe {
            CodeAddressMap::bytecode_move_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::shared_function_info_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            CodeEventLogger::native_context_move_event(p0 as *mut CodeEventLogger, p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { CodeEventLogger::code_moving_gc_event(p0 as *mut CodeEventLogger) },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            CodeAddressMap::code_disable_opt_event(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            CodeEventLogger::code_deopt_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            CodeEventLogger::code_dependency_change_event(
                p0 as *mut CodeEventLogger,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        weak_code_clear_event: |p0| unsafe { CodeEventLogger::weak_code_clear_event(p0 as *mut CodeEventLogger) },
        is_listening_to_code_events: |p0| unsafe {
            CodeEventLogger::is_listening_to_code_events(p0 as *mut CodeEventLogger)
        },
        allows_code_compaction: |p0| unsafe { LogEventListener::allows_code_compaction(p0 as *mut LogEventListener) },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            CodeAddressMap::log_recorded_buffer_abstract_code(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3, p4)
        },
        log_recorded_buffer_2: CodeAddressMap::log_recorded_buffer,
    },
},));

rt::forward!(CodeAddressMap as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);
rt::forward!(CodeAddressMap as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCacheIndexMap {
    pub map: IdentityMap<i32, DefaultAllocationPolicy>,
    pub next_index: i32,
}

impl ObjectCacheIndexMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        IdentityMap::<i32, DefaultAllocationPolicy>::destroy(&raw mut (*this).map);
    }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        Self {
            map: IdentityMap::<i32, DefaultAllocationPolicy>::new(heap, rt::zeroed!(DefaultAllocationPolicy)),
            next_index: 0,
        }
    }

    /// If |obj| is in the map, immediately return true.  Otherwise add it to the
    /// map and return false. In either case set |*index_out| to the index
    /// associated with the map.
    #[inline]
    pub unsafe fn lookup_or_insert(this: *mut Self, obj: TaggedHeapObject, index_out: *mut i32) -> bool {
        let find_result =
            IdentityMap::find_or_insert_tagged(&raw mut (*this).map, TaggedObject::from_tagged_impl(obj.base));
        if !find_result.already_exists {
            let v = (*this).next_index;
            (*this).next_index = v.wrapping_add(1);
            *find_result.entry = v;
        }
        *index_out = *find_result.entry;
        find_result.already_exists
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 { (*this).next_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: SerializerDeserializer,
    /// Used directly by subclasses.
    pub sink: SnapshotByteSink,
    pub isolate: *mut Isolate,
    pub reference_map: SerializerReferenceMap,
    pub external_reference_encoder: ExternalReferenceEncoder,
    pub root_index_map: RootIndexMap,
    pub code_address_map: unique_ptr<CodeAddressMap, default_delete<CodeAddressMap>>,
    pub code_buffer: vector<u8, allocator<u8>>,
    /// To handle stack overflow.
    pub deferred_objects: GlobalHandleVector<HeapObject>,
    pub num_back_refs: i32,
    pub backref_locations: vector<BackrefLocation, allocator<BackrefLocation>>,
    pub backref_counts: vector<u32, allocator<u32>>,
    /// Used to provide deterministic IDs to the serialized dispatch handles.
    pub dispatch_handle_map: UnorderedMapU32JSDispatchHandle,
    /// Objects which have started being serialized, but haven't yet been allocated
    /// with the allocator, are considered "pending". References to them don't have
    /// an allocation to backref to, so instead they are registered as pending
    /// forward references, which are resolved once the object is allocated.
    ///
    /// Forward references are registered in a deterministic order, and can
    /// therefore be identified by an incrementing integer index, which is
    /// effectively an index into a vector of the currently registered forward
    /// refs. The references in this vector might not be resolved in order, so we
    /// can only clear it (and reset the indices) when there are no unresolved
    /// forward refs remaining.
    pub next_forward_ref_id: i32,
    pub unresolved_forward_refs: i32,
    pub forward_refs_per_pending_object: IdentityMapDefaultAllocationPolicy,
    /// Used to keep track of the off-heap backing stores used by TypedArrays/
    /// ArrayBuffers. Note that the index begins at 1 and not 0, because when a
    /// TypedArray has an on-heap backing store, the backing_store pointer in the
    /// corresponding ArrayBuffer will be null, which makes it indistinguishable
    /// from index 0.
    pub seen_backing_stores_index: u32,
    pub recursion_depth: i32,
    pub flags: Flags<u32, u32, u32>,
    pub serializer_tracks_serialization_statistics: bool,
    pub allocation_size: [usize; NUMBER_OF_SNAPSHOT_SPACES as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionScope {
    pub serializer: *mut Serializer,
}

impl RecursionScope {
    #[inline]
    pub unsafe fn new(serializer: *mut Serializer) -> Self {
        let this = Self { serializer };
        (*this.serializer).recursion_depth = (*this.serializer).recursion_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).serializer).recursion_depth = (*(*this).serializer).recursion_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn exceeds_maximum(this: *const Self) -> bool {
        (*(*this).serializer).recursion_depth > Self::MAX_RECURSION_DEPTH
    }

    #[inline]
    pub unsafe fn exceeds_maximum_by(this: *const Self) -> i32 {
        (*(*this).serializer).recursion_depth.wrapping_sub(Self::MAX_RECURSION_DEPTH)
    }

    pub const MAX_RECURSION_DEPTH: i32 = 32;
}

impl rt::Destroy for RecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionScope) { RecursionScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackrefLocation {
    pub position: usize,
    pub index: u32,
    pub length: u8,
}

impl Serializer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(SERIALIZER_VTABLE);
        rt::dcheck!((*this).unresolved_forward_refs == 0);
        IdentityMapDefaultAllocationPolicy::destroy(&raw mut (*this).forward_refs_per_pending_object);
        UnorderedMapU32JSDispatchHandle::destroy(&raw mut (*this).dispatch_handle_map);
        vector::destroy(&raw mut (*this).backref_counts);
        vector::destroy(&raw mut (*this).backref_locations);
        GlobalHandleVector::destroy(&raw mut (*this).deferred_objects);
        vector::destroy(&raw mut (*this).code_buffer);
        unique_ptr::destroy::<(), (), ()>(&raw mut (*this).code_address_map);
        SerializerReferenceMap::destroy(&raw mut (*this).reference_map);
        SnapshotByteSink::destroy(&raw mut (*this).sink);
        SerializerDeserializer::destroy(this as *mut SerializerDeserializer);
    }

    #[inline]
    pub unsafe fn payload(this: *const Self) -> *const vector<u8, allocator<u8>> {
        SnapshotByteSink::data(&raw const (*this).sink)
    }

    #[inline]
    pub unsafe fn reference_map_contains(this: *mut Self, o: DirectHandle<HeapObject>) -> bool {
        !SerializerReferenceMap::lookup_reference_direct_handle(Self::reference_map(this), o).is_null()
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline(always)]
    pub unsafe fn dyn_serialize_deferred_object(this: *mut Self, obj: Handle<HeapObject>) {
        ((**(this as *const *const SerializerVtable)).serialize_deferred_object)(this, rt::same_bytes(obj))
    }

    #[inline(always)]
    pub unsafe fn serialize_object_impl(
        this: *mut Self,
        o: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        ((**(this as *const *const SerializerVtable)).serialize_object_impl)(this, rt::same_bytes(o), slot_type as i32)
    }

    #[inline(always)]
    pub unsafe fn dyn_serialize_sliced_strings_as_sequential_strings(this: *const Self) -> bool {
        ((**(this as *const *const SerializerVtable)).serialize_sliced_strings_as_sequential_strings)(this)
    }

    /// Whether sliced strings are serialized as sequential strings, so that the
    /// deserialized strings do not depend on their parents.
    #[inline]
    pub unsafe fn serialize_sliced_strings_as_sequential_strings(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn try_encode_external_reference(this: *mut Self, addr: usize) -> Maybe<ExternalReferenceEncoderValue> {
        ExternalReferenceEncoder::try_encode(&raw const (*this).external_reference_encoder, addr)
    }

    #[inline(always)]
    pub unsafe fn dyn_trusted_serializer(this: *mut Self) -> *mut TrustedSectionSerializer {
        ((**(this as *const *const SerializerVtable)).trusted_serializer)(this)
    }

    #[inline]
    pub unsafe fn trusted_serializer_mut(this: *mut Self) -> *mut TrustedSectionSerializer { ptr::null_mut() }

    #[inline]
    pub unsafe fn trusted_serializer(this: *const Self) -> *const TrustedSectionSerializer {
        Self::dyn_trusted_serializer(this as *mut Self)
    }

    #[inline]
    pub unsafe fn queue_deferred_object(this: *mut Self, obj: TaggedHeapObject) {
        rt::dcheck!(SerializerReferenceMap::lookup_reference(&raw const (*this).reference_map, obj).is_null());
        GlobalHandleVector::<HeapObject>::push_heap_object(&raw mut (*this).deferred_objects, obj);
    }

    #[inline]
    pub unsafe fn reference_map(this: *mut Self) -> *mut SerializerReferenceMap { &raw mut (*this).reference_map }

    #[inline]
    pub unsafe fn root_index_map(this: *const Self) -> *const RootIndexMap { &raw const (*this).root_index_map }

    #[inline]
    pub unsafe fn allow_unknown_external_references_for_testing(this: *const Self) -> bool {
        bitand_4((*this).flags, Snapshot::ALLOW_UNKNOWN_EXTERNAL_REFERENCES_FOR_TESTING).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn allow_active_isolate_for_testing(this: *const Self) -> bool {
        bitand_4((*this).flags, Snapshot::ALLOW_ACTIVE_ISOLATE_FOR_TESTING).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn reconstruct_read_only_and_shared_object_caches_for_testing(this: *const Self) -> bool {
        bitand_4((*this).flags, Snapshot::RECONSTRUCT_READ_ONLY_AND_SHARED_OBJECT_CACHES_FOR_TESTING).to_mask_type()
            != 0
    }

    #[inline]
    pub unsafe fn allow_serializing_all_trusted_objects(this: *const Self) -> bool {
        bitand_4((*this).flags, Snapshot::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn serializer_tracks_serialization_statistics(this: *const Self) -> bool {
        (*this).serializer_tracks_serialization_statistics
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerVtable {
    pub destroy: unsafe fn(*mut Serializer),
    pub delete: unsafe fn(*mut Serializer),
    pub visit_root_pointers: unsafe fn(*mut Serializer, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut Serializer, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut Serializer, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut Serializer, usize, usize),
    pub synchronize: unsafe fn(*mut Serializer, u32),
    pub collector: unsafe fn(*const Serializer) -> i32,
    pub serialize_deferred_object: unsafe fn(*mut Serializer, usize),
    pub serialize_object_impl: unsafe fn(*mut Serializer, usize, i32),
    pub must_be_deferred: unsafe fn(*mut Serializer, usize) -> bool,
    pub serialize_sliced_strings_as_sequential_strings: unsafe fn(*const Serializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut Serializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut Serializer, u32, ExternalPointerTag) -> bool,
}

pub static SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SerializerVtable {
        destroy: Serializer::destroy,
        delete: |p0| unsafe {
            Serializer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            Serializer::visit_root_pointers(p0, Root::from_raw(p1), p2, rt::same_bytes(p3), rt::same_bytes(p4))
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
        serialize_deferred_object: |p0, p1| unsafe { Serializer::serialize_deferred_object(p0, rt::same_bytes(p1)) },
        serialize_object_impl: |p0, p1, p2| rt::pure_virtual(),
        must_be_deferred: |p0, p1| unsafe { Serializer::must_be_deferred(p0, rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: Serializer::serialize_sliced_strings_as_sequential_strings,
        trusted_serializer: Serializer::trusted_serializer_mut,
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            Serializer::serialize_trusted_external_reference(p0, rt::same_bytes(p1), p2)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerObjectSerializer {
    pub base: ObjectVisitor,
    pub isolate: *mut Isolate,
    pub serializer: *mut Serializer,
    pub object: Handle<HeapObject>,
    pub sink: *mut SnapshotByteSink,
    pub bytes_processed_so_far: i32,
}

impl SerializerObjectSerializer {
    #[inline]
    pub unsafe fn new(serializer: *mut Serializer, obj: Handle<HeapObject>, sink: *mut SnapshotByteSink) -> Self {
        let mut this = Self {
            base: ObjectVisitor::new(),
            isolate: Serializer::isolate(serializer),
            serializer,
            object: obj,
            sink,
            bytes_processed_so_far: 0,
        };
        this.base.vptr = rt::table!(SERIALIZER_OBJECT_SERIALIZER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectVisitor::destroy(this as *mut ObjectVisitor); }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerObjectSerializerVtable {
    pub destroy: unsafe fn(*mut SerializerObjectSerializer),
    pub delete: unsafe fn(*mut SerializerObjectSerializer),
    pub visit_pointers: unsafe fn(*mut SerializerObjectSerializer, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut SerializerObjectSerializer, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut SerializerObjectSerializer, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut SerializerObjectSerializer, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut SerializerObjectSerializer, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut SerializerObjectSerializer, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut SerializerObjectSerializer, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut SerializerObjectSerializer, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut SerializerObjectSerializer, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut SerializerObjectSerializer, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut SerializerObjectSerializer, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut SerializerObjectSerializer, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut SerializerObjectSerializer, usize),
}

impl rt::Destroy for SerializerObjectSerializer {
    #[inline(always)]
    unsafe fn destroy(this: *mut SerializerObjectSerializer) { SerializerObjectSerializer::destroy(this) }
}

pub static SERIALIZER_OBJECT_SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerObjectSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializerObjectSerializerVtable {
            destroy: SerializerObjectSerializer::destroy,
            delete: |p0| unsafe {
                SerializerObjectSerializer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                SerializerObjectSerializer::visit_pointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                SerializerObjectSerializer::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_external_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_internal_reference(p0, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_off_heap_target(p0, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_cpp_heap_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                SerializerObjectSerializer::visit_trusted_pointer(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_protected_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_protected_pointer_protected_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                SerializerObjectSerializer::visit_js_dispatch_table_entry(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe {
                ObjectVisitor::visit_map_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1))
            },
        },
    },));

impl Serializer {
    // Include the non-inl header before the rest of the headers.

    /// Compares obj with not_mapped_symbol root. When V8_EXTERNAL_CODE_SPACE is
    /// enabled it compares full pointers.
    #[inline(always)]
    pub unsafe fn is_not_mapped_symbol(this: *const Self, obj: TaggedHeapObject) -> bool {
        let not_mapped_symbol = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(Self::isolate(this)).not_mapped_symbol().base.base.base,
        );
        // It's possible that an InstructionStream object might have the same
        // compressed value as the not_mapped_symbol, so we must compare full
        // pointers.
        // TODO(v8:11880): Avoid the need for this special case by never putting
        // InstructionStream references anywhere except the CodeDadaContainer
        // objects. In particular, the InstructionStream objects should not appear
        // in serializer's identity map. This should be possible once the
        // IsolateData::builtins table is migrated to contain Code
        // references.
        obj.base.ptr() == not_mapped_symbol.base.ptr()
    }

    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, flags: Flags<u32, u32, u32>) {
        *(this as *mut SerializerDeserializer) = SerializerDeserializer::new();
        (*this).base.base.vptr = rt::table!(SERIALIZER_VTABLE);
        (*this).sink = SnapshotByteSink::new();
        (*this).isolate = isolate;
        (*this).reference_map = SerializerReferenceMap::new(isolate);
        ExternalReferenceEncoder::construct(&raw mut (*this).external_reference_encoder, isolate);
        RootIndexMap::construct(&raw mut (*this).root_index_map, isolate);
        (*this).code_address_map = unique_ptr::new();
        (*this).code_buffer = vector::new();
        (*this).deferred_objects = GlobalHandleVector::new(Isolate::heap_mut(isolate));
        (*this).num_back_refs = 0;
        (*this).backref_locations = vector::new();
        (*this).backref_counts = vector::new();
        (*this).dispatch_handle_map = UnorderedMapU32JSDispatchHandle::new();
        (*this).next_forward_ref_id = 0;
        (*this).unresolved_forward_refs = 0;
        (*this).forward_refs_per_pending_object =
            IdentityMapDefaultAllocationPolicy::new(Isolate::heap_mut(isolate), rt::zeroed!(DefaultAllocationPolicy));
        (*this).seen_backing_stores_index = 1;
        (*this).recursion_depth = 0;
        (*this).flags = flags;
        (*this).serializer_tracks_serialization_statistics = true;
        (*this).allocation_size = [0; NUMBER_OF_SNAPSHOT_SPACES as usize];
    }

    pub unsafe fn count_allocation(this: *mut Self, map: Tagged<Map>, size: i32, space: SnapshotSpace) {
        // DCHECK(v8_flags.serialization_statistics);
        let space_number = space as i32;
        let p = (&raw mut (*this).allocation_size as *mut usize).offset(space_number as isize);
        *p = (*p).wrapping_add(size as usize);
    }

    pub unsafe fn total_allocation_size(this: *const Self) -> i32 {
        let mut sum: i32 = 0;
        for space in 0..NUMBER_OF_SNAPSHOT_SPACES {
            sum = sum.wrapping_add(*(&raw const (*this).allocation_size as *const usize).offset(space as isize) as i32);
        }
        sum
    }
}

pub unsafe fn to_string(space: SnapshotSpace) -> *const i8 {
    match space {
        SnapshotSpace::ReadOnlyHeap => c"ReadOnlyHeap".as_ptr(),
        SnapshotSpace::Old => c"Old".as_ptr(),
        SnapshotSpace::Code => c"Code".as_ptr(),
        SnapshotSpace::Trusted => c"Trusted".as_ptr(),
    }
}

impl Serializer {
    pub unsafe fn output_statistics(this: *mut Self, name: *const i8) {
        if !V8_FLAGS.serialization_statistics.to_value() {
            return;
        }
        printf(c"%s:\n".as_ptr(), rt::va!(name));
        if !Self::serializer_tracks_serialization_statistics(this) {
            printf(c"  <serialization statistics are not tracked>\n".as_ptr(), rt::va!());
            return;
        }
        printf(c"  Spaces (bytes):\n".as_ptr(), rt::va!());
        for space in rt::values_in(ALL_SNAPSHOT_SPACES.p()) {
            printf(c"%16s".as_ptr(), rt::va!(to_string(space)));
        }
        printf(c"\n".as_ptr(), rt::va!());
        for space in rt::values_in(ALL_SNAPSHOT_SPACES.p()) {
            printf(
                c"%16zu".as_ptr(),
                rt::va!(*(&raw mut (*this).allocation_size as *mut usize).offset(space as isize)),
            );
        }
        printf(c"\n".as_ptr(), rt::va!());
    }
}

pub static ALL_SNAPSHOT_SPACES: rt::Const<[SnapshotSpace; 3]> =
    rt::Const::new([SnapshotSpace::ReadOnlyHeap, SnapshotSpace::Old, SnapshotSpace::Code]);

impl Serializer {
    pub unsafe fn serialize_deferred_objects(this: *mut Self) {
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"Serializing deferred objects\n".as_ptr(), rt::va!());
        }
        let while_with_handle_isolate = Self::isolate(this);
        let mut should_exit = !!GlobalHandleVector::<HeapObject>::empty(&raw const (*this).deferred_objects);
        let mut while_with_handle_it: i32 = 0;
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(while_with_handle_isolate));
                while !GlobalHandleVector::<HeapObject>::empty(&raw const (*this).deferred_objects)
                    && (while_with_handle_it < 1024 || {
                        should_exit = false;
                        false
                    })
                {
                    'next: {
                        let obj = handle::<HeapObject, TaggedHeapObject>(
                            GlobalHandleVector::<HeapObject>::pop(&raw mut (*this).deferred_objects),
                            Self::isolate(this),
                        );
                        let back_reference = SerializerReferenceMap::lookup_reference_direct_handle(
                            Self::reference_map(this),
                            DirectHandle::from_handle(obj),
                        );
                        if !back_reference.is_null() {
                            if V8_FLAGS.trace_serializer.to_value() {
                                printf(c" Deferred heap object ".as_ptr(), rt::va!());
                                short_print(obj.deref_heap_object().base, *stdout.p());
                                printf(c" was already serialized\n".as_ptr(), rt::va!());
                            }
                            break 'next;
                        }
                        if V8_FLAGS.trace_serializer.to_value() {
                            printf(c" Encoding deferred heap object\n".as_ptr(), rt::va!());
                        }
                        Self::dyn_serialize_deferred_object(this, obj);
                    }
                    while_with_handle_it = while_with_handle_it.wrapping_add(1);
                }
            }
            while_with_handle_it = 0;
        }
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::SYNCHRONIZE,
            c"Finished with deferred objects".as_ptr(),
        );
    }

    pub unsafe fn serialize_deferred_object(this: *mut Self, obj: Handle<HeapObject>) {
        rt::scoped!(
            SerializerObjectSerializer,
            obj_serializer = SerializerObjectSerializer::new(this, obj, &raw mut (*this).sink)
        );
        SerializerObjectSerializer::serialize(&raw mut obj_serializer, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn serialize_object(
        this: *mut Self,
        mut obj: Handle<HeapObject>,
        slot_type: SerializerDeserializerSlotType,
    ) {
        if is_inaccessible(obj.deref_heap_object()) {
            // Only some roots are inaccessible.
            Self::serialize_root(this, obj.deref_heap_object());
            // DCHECK(result);
            return;
        }
        if is_thin_string_heap_object(obj.deref_heap_object()) {
            // ThinStrings are just an indirection to an internalized string, so elide
            // the indirection and serialize the actual string directly.
            obj = Handle::<HeapObject>::from_handle(handle::<InternalizedString, Tagged<InternalizedString>>(
                ThinString::actual(
                    cast::<ThinString, HeapObject, _, Tagged<ThinString>>(obj.deref_heap_object()).arrow(),
                ),
                Self::isolate(this),
            ));
        } else if is::<
            HeapObject,
            _,
            CastTraitsImpl<Code>,
            CastTraitsCode,
            (),
            false,
            (),
            CastTraitsCode,
            (),
            _,
            _,
            _,
            _,
            _,
        >(obj.deref_heap_object())
        {
            let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj.deref_heap_object());
            // The only expected Code objects here are baseline code and builtins.
            if matches!(Code::kind(code.arrow()), CodeKind::BASELINE) {
                // For now just serialize the BytecodeArray instead of baseline code.
                // TODO(v8:11429,pthier): Handle Baseline code in cases we want to
                // serialize it.
                sbxcheck!(outside_sandbox(code.base.address()), c"OutsideSandbox(code.address())");
                obj = Handle::<HeapObject>::from_handle(handle::<
                    Union<BytecodeArray, InterpreterData>,
                    TaggedUnion<Union<BytecodeArray, InterpreterData>>,
                >(
                    Code::bytecode_or_interpreter_data(code.arrow()),
                    Self::isolate(this),
                ));
            } else {
                check!(Code::is_builtin(code.arrow()), c"code->is_builtin()");
            }
        }
        Self::serialize_object_impl(this, obj, slot_type);
    }

    pub unsafe fn must_be_deferred(this: *mut Self, object: TaggedHeapObject) -> bool { false }

    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut current = start;
        while current.base.lt(end.base) {
            Self::serialize_root_object(this, current);
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut current.base);
        }
    }

    pub unsafe fn serialize_root_object(this: *mut Self, slot: FullObjectSlot) {
        let o = slot.deref();
        if is_smi_object(o) {
            Self::put_smi_root(this, slot);
        } else {
            Self::serialize_object(
                this,
                Handle::with_location(slot.base.location()),
                SerializerDeserializerSlotType::AnySlot,
            );
        }
    }

    /// Returns true if the object was successfully serialized as a root.
    pub unsafe fn serialize_root(this: *mut Self, obj: TaggedHeapObject) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        // Derived serializers are responsible for determining if the root has
        // actually been serialized before calling this.
        if RootIndexMap::lookup(Self::root_index_map(this), obj, &raw mut root_index) {
            Self::put_root(this, root_index);
            return true;
        }
        false
    }

    /// Returns true if the object was successfully serialized as back reference.
    pub unsafe fn serialize_back_reference(this: *mut Self, obj: TaggedHeapObject) -> bool {
        let reference = SerializerReferenceMap::lookup_reference(&raw const (*this).reference_map, obj);
        if reference.is_null() {
            return false;
        }
        // Encode the location of an already deserialized object in order to write
        // its location into a later object.  We can encode the location as an
        // offset from the start of the deserialized objects or as an offset
        // backwards from the current allocation pointer.
        if (*reference).is_attached_reference() {
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Encoding attached reference %d\n".as_ptr(), rt::va!((*reference).attached_reference_index()));
            }
            Self::put_attached_reference(this, *reference);
        } else {
            // DCHECK(reference->is_back_reference());
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Encoding back reference to: ".as_ptr(), rt::va!());
                short_print(obj.base, *stdout.p());
                printf(c"\n".as_ptr(), rt::va!());
            }
            Self::put_back_reference(this, obj, *reference);
        }
        true
    }

    /// Returns true if the object was successfully serialized as pending object.
    pub unsafe fn serialize_pending_object(this: *mut Self, obj: TaggedHeapObject) -> bool {
        let refs_to_object = IdentityMapDefaultAllocationPolicy::find_tagged(
            &raw const (*this).forward_refs_per_pending_object,
            TaggedObject::from_tagged_impl(obj.base),
        );
        if refs_to_object.is_null() {
            return false;
        }
        Self::put_pending_forward_reference(this, refs_to_object);
        true
    }

    /// Returns true if the given heap object is a bytecode handler code object.
    pub unsafe fn object_is_bytecode_handler(this: *const Self, obj: TaggedHeapObject) -> bool {
        if !is::<HeapObject, _, CastTraitsImpl<Code>, CastTraitsCode, (), false, (), CastTraitsCode, (), _, _, _, _, _>(
            obj,
        ) {
            return false;
        }
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj);
        matches!(Code::kind(code.arrow()), CodeKind::BYTECODE_HANDLER)
    }

    pub unsafe fn put_root(this: *mut Self, root: RootIndex) {
        let root_index = root as i32;
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(Isolate::root(Self::isolate(this), root));
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding root %d:".as_ptr(), rt::va!(root_index));
            short_print(object.base, *stdout.p());
            printf(c"\n".as_ptr(), rt::va!());
        }
        rt::check!(!RootsTable::is_in_trusted_object_map_list(root) || (RootsTable::is_in_serializable_trusted_object_map_list(root) || Self::allow_serializing_all_trusted_objects(this)), v8_fatal, c"RootsTable::IsInTrustedObjectMapList(root) implies RootsTable::IsInSerializableTrustedObjectMapList(root) || allow_serializing_all_trusted_objects()");
        // Assert that the first 32 root array items are a conscious choice. They are
        // chosen so that the most common ones can be encoded more efficiently.
        const { assert!(RootIndex::ArgumentsMarker as i32 == SerializerDeserializer::ROOT_ARRAY_CONSTANTS_COUNT) };
        // TODO(ulan): Check that it works with young large objects.
        if root_index < SerializerDeserializer::ROOT_ARRAY_CONSTANTS_COUNT
            && !HeapLayout::in_young_generation_heap_object(object)
        {
            SnapshotByteSink::put(
                &raw mut (*this).sink,
                BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::encode(
                    root,
                ),
                c"RootConstant".as_ptr(),
            );
        } else {
            SnapshotByteSink::put(
                &raw mut (*this).sink,
                SerializerDeserializer::ROOT_ARRAY,
                c"RootSerialization".as_ptr(),
            );
            SnapshotByteSink::put_uint30(&raw mut (*this).sink, root_index as u32, c"root_index".as_ptr());
        }
    }

    pub unsafe fn put_smi_root(this: *mut Self, slot: FullObjectSlot) {
        // Serializing a smi root in compressed pointer builds will serialize the
        // full object slot (of SYSTEM_POINTER_SIZE) to avoid complications during
        // deserialization (endianness or smi sequences).
        const { assert!(SLOT_DATA_SIZE_USIZE == size_of::<usize>()) };
        const { assert!(SLOT_DATA_SIZE_USIZE == SYSTEM_POINTER_SIZE as usize) };
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(SIZE_IN_TAGGED),
            c"Smi".as_ptr(),
        );
        let mut raw_value = cast::<Smi, Object, _, TaggedSmi>(slot.deref()).base.ptr();
        let raw_value_as_bytes = &raw mut raw_value as *const u8;
        SnapshotByteSink::put_raw(
            &raw mut (*this).sink,
            raw_value_as_bytes,
            BYTES_TO_OUTPUT as usize,
            c"Bytes".as_ptr(),
        );
    }
}

pub const BYTES_TO_OUTPUT: i32 = SLOT_DATA_SIZE_USIZE as i32;

pub const SIZE_IN_TAGGED: i32 = SLOT_DATA_SIZE_USIZE as i32 >> TAGGED_SIZE_LOG2;

impl Serializer {
    pub unsafe fn put_back_reference(this: *mut Self, object: TaggedHeapObject, reference: SerializerReference) {
        let index = reference.back_ref_index();
        // DCHECK_EQ(object, *back_refs[index]);
        let pos = SnapshotByteSink::position(&raw const (*this).sink);
        SnapshotByteSink::put(&raw mut (*this).sink, SerializerDeserializer::BACKREF, c"Backref".as_ptr());
        SnapshotByteSink::put_uint30(&raw mut (*this).sink, index, c"BackRefIndex".as_ptr());
        let len = checked_cast_u8_usize(SnapshotByteSink::position(&raw const (*this).sink).wrapping_sub(pos));
        vector::push_back(&raw mut (*this).backref_locations, BackrefLocation { position: pos, index, length: len });
        if index as usize >= vector::<u32, allocator<u32>>::size_u32(&raw const (*this).backref_counts) {
            vector::<u32, allocator<u32>>::resize_with_value_u32(
                &raw mut (*this).backref_counts,
                (*this).num_back_refs as usize,
                &0,
            );
        }
        let p = vector::<u32, allocator<u32>>::index_mut_u32(&raw mut (*this).backref_counts, index as usize);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn put_attached_reference(this: *mut Self, reference: SerializerReference) {
        rt::dcheck!(reference.is_attached_reference());
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::ATTACHED_REFERENCE,
            c"AttachedRef".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).sink,
            reference.attached_reference_index(),
            c"AttachedRefIndex".as_ptr(),
        );
    }

    pub unsafe fn put_repeat_root(this: *mut Self, repeat_count: i32, root_index: RootIndex) {
        if repeat_count <= SerializerDeserializer::LAST_ENCODABLE_FIXED_REPEAT_ROOT_COUNT {
            SnapshotByteSink::put(
                &raw mut (*this).sink,
                <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_REPEAT_ROOT }, 2, 17>>::encode::<2>(repeat_count),
                c"FixedRepeatRoot".as_ptr(),
            );
        } else {
            SnapshotByteSink::put(
                &raw mut (*this).sink,
                SerializerDeserializer::VARIABLE_REPEAT_ROOT,
                c"VariableRepeatRoot".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                &raw mut (*this).sink,
                VariableRepeatRootCount::encode(repeat_count) as u32,
                c"repeat count".as_ptr(),
            );
        }
        rt::dcheck!(root_index as u32 <= 255);
        SnapshotByteSink::put(&raw mut (*this).sink, root_index as u8, c"root index".as_ptr());
    }

    /// Emit a marker noting that this slot is a forward reference to the an
    /// object which has not yet been serialized.
    pub unsafe fn put_pending_forward_reference(this: *mut Self, refs: *mut *mut vector<i32, allocator<i32>>) {
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::REGISTER_PENDING_FORWARD_REF,
            c"RegisterPendingForwardRef".as_ptr(),
        );
        (*this).unresolved_forward_refs = (*this).unresolved_forward_refs.wrapping_add(1);
        // Register the current slot with the pending object.
        let forward_ref_id = (*this).next_forward_ref_id;
        (*this).next_forward_ref_id = forward_ref_id.wrapping_add(1);
        if (*refs).is_null() {
            // The IdentityMap holding the pending object reference vectors does not
            // support non-trivial types; in particular it doesn't support destructors
            // on values. So, we manually allocate a vector with new, and delete it when
            // resolving the pending object.
            *refs = rt::new_at(
                rt::operator_new(size_of::<vector<i32, allocator<i32>>>()) as *mut vector<i32, allocator<i32>>,
                vector::<i32, allocator<i32>>::new(),
            );
        }
        vector::push_back_copy(*refs, forward_ref_id);
    }

    /// Resolve the given previously registered forward reference to the current
    /// object.
    pub unsafe fn resolve_pending_forward_reference(this: *mut Self, forward_reference_id: i32) {
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::RESOLVE_PENDING_FORWARD_REF,
            c"ResolvePendingForwardRef".as_ptr(),
        );
        SnapshotByteSink::put_uint30(&raw mut (*this).sink, forward_reference_id as u32, c"with this index".as_ptr());
        (*this).unresolved_forward_refs = (*this).unresolved_forward_refs.wrapping_sub(1);
        // If there are no more unresolved forward refs, reset the forward ref id to
        // zero so that future forward refs compress better.
        if (*this).unresolved_forward_refs == 0 {
            (*this).next_forward_ref_id = 0;
        }
    }

    pub unsafe fn encode_external_reference(this: *mut Self, addr: usize) -> ExternalReferenceEncoderValue {
        let result = ExternalReferenceEncoder::try_encode(&raw const (*this).external_reference_encoder, addr);
        if result.is_nothing() {
            let addr_ptr = addr as *mut rt::c_void;
            OS::print_error(c"Unknown external reference %p.\n".as_ptr(), rt::va!(addr_ptr));
            OS::print_error(c"%s\n".as_ptr(), rt::va!(ExternalReferenceTable::resolve_symbol(addr_ptr)));
            OS::abort();
        }
        Maybe::from_just(&raw const result)
    }

    #[inline(always)]
    pub unsafe fn dyn_serialize_trusted_external_reference(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        ((**(this as *const *const SerializerVtable)).serialize_trusted_external_reference)(
            this,
            rt::same_bytes(reference),
            tag,
        )
    }

    /// Returns true if the sandboxed external reference was serialized as a
    /// reference into the trusted section.
    /// The untrusted section must not contain external pointers or their tags, so
    /// it refers to them by index into a table in the trusted section.
    pub unsafe fn serialize_trusted_external_reference(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        let trusted = Self::dyn_trusted_serializer(this);
        if !true || trusted.is_null() {
            return false;
        }
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::TRUSTED_EXTERNAL_REF,
            c"TrustedExternalRef".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).sink,
            TrustedSectionSerializer::add_external_reference(trusted, reference, tag),
            c"TrustedExternalRefIndex".as_ptr(),
        );
        true
    }

    /// Returns true if the resource of an external string was serialized as a
    /// reference into the trusted section, see kExternalStringResource.
    pub unsafe fn serialize_trusted_external_string_resource(
        this: *mut Self,
        reference: ExternalReferenceEncoderValue,
    ) -> bool {
        let trusted = Self::dyn_trusted_serializer(this);
        if !true || trusted.is_null() {
            return false;
        }
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::TRUSTED_EXTERNAL_REF,
            c"TrustedExternalRef".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).sink,
            TrustedSectionSerializer::add_cpp_heap_pointer(trusted, reference, EXTERNAL_STRING_RESOURCE_TAG),
            c"TrustedExternalRefIndex".as_ptr(),
        );
        true
    }

    /// Returns true if |obj| was serialized as a reference to an export of the
    /// trusted section.
    /// The untrusted section can only reach exposed trusted objects, and exports
    /// all of them. Which trusted objects a code cache may contain is decided by
    /// SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOT_LIST (see Serializer::put_root).
    pub unsafe fn serialize_trusted_export(this: *mut Self, obj: TaggedHeapObject) -> bool {
        let trusted = Self::dyn_trusted_serializer(this);
        if !true || trusted.is_null() || !is_exposed_trusted_object(obj) {
            return false;
        }
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding trusted export reference to: ".as_ptr(), rt::va!());
            short_print(obj.base, *stdout.p());
            printf(c"\n".as_ptr(), rt::va!());
        }
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::TRUSTED_EXPORT_REF,
            c"TrustedExportRef".as_ptr(),
        );
        SnapshotByteSink::put_uint30(
            &raw mut (*this).sink,
            TrustedSectionSerializer::export(trusted, obj),
            c"TrustedExportIndex".as_ptr(),
        );
        true
    }

    /// Register that the given object shouldn't be immediately serialized, but
    /// will be serialized later and any references to it should be pending forward
    /// references.
    pub unsafe fn register_object_is_pending(this: *mut Self, obj: TaggedHeapObject) {
        if Self::is_not_mapped_symbol(this, obj) {
            return;
        }
        // Add the given object to the pending objects -> forward refs map.
        IdentityMapDefaultAllocationPolicy::find_or_insert_tagged(
            &raw mut (*this).forward_refs_per_pending_object,
            TaggedObject::from_tagged_impl(obj.base),
        );
        // If the above emplace didn't actually add the object, then the object must
        // already have been registered pending by deferring. It might not be in the
        // deferred objects queue though, since it may be the very object we just
        // popped off that queue, so just check that it can be deferred.
        // DCHECK_IMPLIES(find_result.already_exists, *find_result.entry != nullptr);
        // DCHECK_IMPLIES(find_result.already_exists, can_be_deferred(obj, SlotType::AnySlot));
    }

    /// Resolve the given pending object reference with the current object.
    pub unsafe fn resolve_pending_object(this: *mut Self, obj: TaggedHeapObject) {
        if Self::is_not_mapped_symbol(this, obj) {
            return;
        }
        let mut refs = ptr::null_mut::<vector<i32, allocator<i32>>>();
        check!(
            IdentityMapDefaultAllocationPolicy::delete_tagged(
                &raw mut (*this).forward_refs_per_pending_object,
                TaggedObject::from_tagged_impl(obj.base),
                &raw mut refs
            ),
            c"forward_refs_per_pending_object_.Delete(obj, &refs)"
        );
        if !refs.is_null() {
            for index in rt::values(vector::begin_mut(refs).__i, vector::end_mut(refs).__i) {
                Self::resolve_pending_forward_reference(this, index);
            }
            // See put_pending_forward_reference -- we have to manually manage the memory
            // of non-trivial IdentityMap values.
            if !refs.is_null() {
                vector::destroy(refs);
                rt::operator_delete(refs as *mut rt::c_void);
            }
        }
    }

    pub unsafe fn optimize_back_references(this: *mut Self) {
        rt::scoped!(vector<u32, allocator<u32>>, candidates = vector::<u32, allocator<u32>>::new());
        let mut i: u32 = 0;
        while (i as usize) < vector::<u32, allocator<u32>>::size_u32(&raw const (*this).backref_counts) {
            if *vector::<u32, allocator<u32>>::index_mut_u32(&raw mut (*this).backref_counts, i as usize) >= 2 {
                vector::<u32, allocator<u32>>::push_back_copy_u32(&raw mut candidates, i);
            }
            i = i.wrapping_add(1);
        }
        if vector::empty(&raw const candidates) {
            vector::clear(&raw mut (*this).backref_locations);
            vector::clear(&raw mut (*this).backref_counts);
            return;
        }
        if vector::<u32, allocator<u32>>::size_u32(&raw const candidates)
            > SerializerDeserializer::FIXED_BACKREF_COUNT as usize
        {
            partial_sort(
                vector::begin_mut(&raw mut candidates),
                vector::begin_mut(&raw mut candidates).add(SerializerDeserializer::FIXED_BACKREF_COUNT as isize),
                vector::end_mut(&raw mut candidates),
                move |a: u32, b: u32| -> bool {
                    if *vector::<u32, allocator<u32>>::index_mut_u32(&raw mut (*this).backref_counts, a as usize)
                        != *vector::<u32, allocator<u32>>::index_mut_u32(&raw mut (*this).backref_counts, b as usize)
                    {
                        return *vector::<u32, allocator<u32>>::index_mut_u32(
                            &raw mut (*this).backref_counts,
                            a as usize,
                        ) > *vector::<u32, allocator<u32>>::index_mut_u32(
                            &raw mut (*this).backref_counts,
                            b as usize,
                        );
                    }
                    a > b
                },
            );
            vector::<u32, allocator<u32>>::resize_u32(
                &raw mut candidates,
                SerializerDeserializer::FIXED_BACKREF_COUNT as usize,
            );
        }
        // -1: not selected; -2: selected, awaiting 1st occurrence; >= 0: fixed slot.
        rt::scoped!(vector<i16, allocator<i16>>, fixed_slot = vector::<i16, allocator<i16>>::with_n_and_value_2(vector::<u32, allocator<u32>>::size_u32(&raw const (*this).backref_counts), &-1));
        for index in rt::values(vector::begin_mut(&raw mut candidates).__i, vector::end_mut(&raw mut candidates).__i) {
            *vector::index_mut(&raw mut fixed_slot, index as usize) = -2;
        }
        let data = SnapshotByteSink::mutable_data(&raw mut (*this).sink);
        let mut read_pos: usize = 0;
        let mut write_pos: usize = 0;
        let mut next_slot: i16 = 0;
        for loc in rt::each(
            vector::begin_mut(&raw mut (*this).backref_locations).__i,
            vector::end_mut(&raw mut (*this).backref_locations).__i,
        ) {
            let slot = *vector::index_mut(&raw mut fixed_slot, (*loc).index as usize);
            if slot == -1 {
                continue;
            }
            if slot == -2 {
                rt::dcheck!(*data.add((*loc).position) == SerializerDeserializer::BACKREF);
                *data.add((*loc).position) = SerializerDeserializer::REGISTER_FIXED_BACKREF;
                *vector::index_mut(&raw mut fixed_slot, (*loc).index as usize) = next_slot;
                next_slot = next_slot.wrapping_add(1);
                continue;
            }
            let span = (*loc).position.wrapping_sub(read_pos);
            if write_pos != read_pos && span > 0 {
                rt::memmove(data.add(write_pos) as *mut rt::c_void, data.add(read_pos) as *const rt::c_void, span);
            }
            write_pos = write_pos.wrapping_add(span);
            let v = write_pos;
            write_pos = v.wrapping_add(1);
            *data.add(v) =
                <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_BACKREF }, 0, 127>>::encode_fixed_backref(
                    slot as i32,
                );
            read_pos = (*loc).position.wrapping_add((*loc).length as usize);
        }
        if write_pos != read_pos {
            let tail = SnapshotByteSink::position(&raw const (*this).sink).wrapping_sub(read_pos);
            if tail > 0 {
                rt::memmove(data.add(write_pos) as *mut rt::c_void, data.add(read_pos) as *const rt::c_void, tail);
            }
            write_pos = write_pos.wrapping_add(tail);
            SnapshotByteSink::resize(&raw mut (*this).sink, write_pos);
        }
        vector::clear(&raw mut (*this).backref_locations);
        vector::clear(&raw mut (*this).backref_counts);
    }

    /// get_int reads 4 bytes at once, requiring padding at the end.
    /// Use padding_offset to specify the space you want to use after padding.
    pub unsafe fn pad(this: *mut Self, padding_offset: i32) {
        // DCHECK(backref_locations.empty());
        // The non-branching get_int will read up to 3 bytes too far, so we need
        // to pad the snapshot to make sure we don't read over the end.
        for _ in 0..(size_of::<i32>() - 1) as u32 {
            SnapshotByteSink::put(&raw mut (*this).sink, SerializerDeserializer::NOP, c"Padding".as_ptr());
        }
        // Pad up to pointer size for checksum.
        while !is_aligned_usize_isize(
            SnapshotByteSink::position(&raw const (*this).sink).wrapping_add(padding_offset as usize),
            POINTER_ALIGNMENT,
        ) {
            SnapshotByteSink::put(&raw mut (*this).sink, SerializerDeserializer::NOP, c"Padding".as_ptr());
        }
    }

    pub unsafe fn finish_untrusted_section(this: *mut Self) {
        SnapshotByteSink::put(
            &raw mut (*this).sink,
            SerializerDeserializer::SYNCHRONIZE,
            c"EndOfUntrustedSection".as_ptr(),
        );
        Self::optimize_back_references(this);
        Self::pad(this, 0);
    }

    /// We may not need the code address map for logging for every instance
    /// of the serializer.  Initialize it on demand.
    pub unsafe fn initialize_code_address_map(this: *mut Self) {
        Isolate::initialize_logging_and_counters((*this).isolate);
        unique_ptr::assign_move::<(), (), ()>(
            &raw mut (*this).code_address_map,
            &mut rt::scoped(make_unique_isolate::<CodeAddressMap, _>((*this).isolate)).0,
        );
    }

    pub unsafe fn copy_code(this: *mut Self, istream: Tagged<InstructionStream>) -> Tagged<InstructionStream> {
        vector::clear(&raw mut (*this).code_buffer); // Clear buffer without deleting backing store.
        // Add InstructionStream padding which is usually added by the allocator.
        // While this doesn't guarantee the exact same alignment, it's enough to
        // fulfill the alignment requirements of writes during relocation.
        vector::resize(&raw mut (*this).code_buffer, InstructionStream::CODE_ALIGNMENT_MINUS_CODE_HEADER as usize);
        let size = InstructionStream::size(istream.arrow());
        vector::<u8, allocator<u8>>::insert_copy_with_last_u8_ptr(
            &raw mut (*this).code_buffer,
            __wrap_iter::from_ptr(vector::end_mut(&raw mut (*this).code_buffer)),
            istream.base.address() as *mut u8,
            istream.base.address().wrapping_add(size as usize) as *mut u8,
        );
        // When pointer compression is enabled the checked cast will try to
        // decompress map field of off-heap InstructionStream object.
        unchecked_cast_heap_object(HeapObject::from_address(vector::index_mut(
            &raw mut (*this).code_buffer,
            InstructionStream::CODE_ALIGNMENT_MINUS_CODE_HEADER as usize,
        ) as usize))
    }
}

impl SerializerObjectSerializer {
    pub unsafe fn serialize_prologue(this: *mut Self, space: SnapshotSpace, size: i32, map: Tagged<Map>) {
        if (*(*this).serializer).code_address_map.to_bool() {
            let code_name = CodeAddressMap::lookup(
                (*(*this).serializer).code_address_map.arrow(),
                HeapObject::address((*this).object.arrow_heap_object().arrow()),
            );
            if V8_FLAGS.log.to_value() {
                V8FileLogger::code_name_event(
                    Isolate::v8_file_logger((*(*this).serializer).isolate),
                    HeapObject::address((*this).object.arrow_heap_object().arrow()),
                    SnapshotByteSink::position((*this).sink) as i32,
                    code_name,
                );
            }
        }
        let _cmp = cmp_gt_impl(size, TAGGED_SIZE);
        rt::check!(_cmp, v8_fatal, c"size > kTaggedSize");
        sbxcheck!(is_aligned_i32_i32(size, TAGGED_SIZE), c"IsAligned(size, kTaggedSize)");
        if is_meta_map_heap_object((*this).object.deref_heap_object()) {
            if map.base.base.eq(ReadOnlyRoots::from_isolate(Self::isolate(this)).meta_map().base.base.base) {
                rt::dcheck!(matches!(space, SnapshotSpace::ReadOnlyHeap));
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::NEW_CONTEXTLESS_META_MAP,
                    c"NewContextlessMetaMap".as_ptr(),
                );
                SnapshotByteSink::put_uint30(
                    (*this).sink,
                    Map::instance_type(map.arrow()) as u32,
                    c"MetaMapInstanceType".as_ptr(),
                );
            } else {
                rt::dcheck!(matches!(space, SnapshotSpace::Old));
                // DCHECK(IsContext(map->native_context_or_null()));
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::NEW_CONTEXTFUL_META_MAP,
                    c"NewContextfulMetaMap".as_ptr(),
                );
                SnapshotByteSink::put_uint30(
                    (*this).sink,
                    Map::instance_type(map.arrow()) as u32,
                    c"MetaMapInstanceType".as_ptr(),
                );
                // Defer serialization of the native context in order to break
                // a potential cycle through the map slot:
                //   MAP -> meta map -> NativeContext -> ... -> MAP
                // Otherwise it'll be a "forward ref to a map" problem: deserializer
                // will not be able to create {obj} because {MAP} is not deserialized yet.
                let native_context = Map::native_context(map.arrow());
                // Sanity check - the native context must not be serialized yet since
                // it has a contextful map and thus the respective meta map must be
                // serialized first. So we don't have to search the native context
                // among the back refs before adding it to the deferred queue.
                rt::dcheck!(
                    SerializerReferenceMap::lookup_reference(
                        Serializer::reference_map((*this).serializer),
                        native_context.base
                    )
                    .is_null()
                );
                if IdentityMapDefaultAllocationPolicy::find_tagged(
                    &raw const (*(*this).serializer).forward_refs_per_pending_object,
                    TaggedObject::from_tagged_impl(native_context.base.base),
                )
                .is_null()
                {
                    Serializer::register_object_is_pending((*this).serializer, native_context.base);
                    Serializer::queue_deferred_object((*this).serializer, native_context.base);
                }
            }
            rt::dcheck!(size == Map::SIZE);
        } else {
            SnapshotByteSink::put(
                (*this).sink,
                BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(space),
                c"NewObject".as_ptr(),
            );
            // Until the space for the object is allocated, it is considered "pending".
            Serializer::register_object_is_pending((*this).serializer, (*this).object.deref_heap_object());
            // Serialize map (first word of the object) before anything else, so that
            // the deserializer can access it when allocating. Make sure that the map
            // is known to be being serialized for the map slot, so that it is not
            // deferred.
            rt::dcheck!(is_map_heap_object(map.base));
            Serializer::serialize_object(
                (*this).serializer,
                Handle::from_handle(handle::<Map, Tagged<Map>>(map, Self::isolate(this))),
                SerializerDeserializerSlotType::MapSlot,
            );
            // The deserializer reads the size of fixed-size objects from their map.
            if Map::instance_size_in_words(map.arrow()) == VARIABLE_SIZE_SENTINEL {
                SnapshotByteSink::put_uint30(
                    (*this).sink,
                    (size >> OBJECT_ALIGNMENT_BITS) as u32,
                    c"ObjectSizeInWords".as_ptr(),
                );
            }
            if is_extended_map_heap_object((*this).object.deref_heap_object()) {
                // Extended maps store their actual size in bit_field_ex, write it
                // upfront to make sure the ExtendedMap size can be fully initialized,
                // before deserializing tagged fields which might cause GC.
                // It must be serialized right after the map field.
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::EXTENDED_MAP_BIT_FIELD_EX,
                    c"NewExtendedMap".as_ptr(),
                );
                SnapshotByteSink::put(
                    (*this).sink,
                    ExtendedMap::bit_field_ex(
                        cast::<ExtendedMap, HeapObject, _, Tagged<ExtendedMap>>((*this).object.deref_heap_object())
                            .arrow(),
                    )
                    .base
                    .to_value(),
                    c"ExtendedMap::bit_field_ex".as_ptr(),
                );
            }
            // Make sure the map serialization didn't accidentally recursively serialize
            // this object.
            // DCHECK_IMPLIES(!serializer->is_not_mapped_symbol(*object),
            //     serializer->reference_map()->lookup_reference(object) == nullptr);
            // To support deserializing pending objects referenced through indirect
            // pointers, we need to make sure that the 'self' indirect pointer is
            // initialized before the pending reference is resolved. Otherwise, the
            // object cannot be referenced.
            if is_exposed_trusted_object((*this).object.deref_heap_object()) {
                let _cmp = cmp_eq_impl_snapshot_space(space, SnapshotSpace::Trusted);
                rt::check!(_cmp, v8_fatal, c"space == SnapshotSpace::kTrusted");
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::INITIALIZE_SELF_TRUSTED_POINTER,
                    c"InitializeSelfTrustedPointer".as_ptr(),
                );
            }
            // Now that the object is allocated, we can resolve pending references to
            // it.
            Serializer::resolve_pending_object((*this).serializer, (*this).object.deref_heap_object());
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            Serializer::count_allocation(
                (*this).serializer,
                HeapObject::map((*this).object.arrow_heap_object().arrow()),
                size,
                space,
            );
        }
        // The snapshot should only contain internalized strings (since these end up
        // in RO space). If this DCHECK fails, allocate the object String through
        // Factory::InternalizeString instead.
        // TODO(jgruber,v8:13789): Try to enable this DCHECK once custom snapshots
        // can extend RO space. We may have to do a pass over the heap prior to
        // serialization that in-place converts all strings to internalized strings.
        // DCHECK_IMPLIES(object->IsString(), object->is_internalized_string());

        // Mark this object as already serialized, and add it to the reference map so
        // that it can be accessed by backreference by future objects.
        (*(*this).serializer).num_back_refs = (*(*this).serializer).num_back_refs.wrapping_add(1);
        if !Serializer::is_not_mapped_symbol((*this).serializer, (*this).object.deref_heap_object()) {
            // Only add the object to the map if it's not not_mapped_symbol, else
            // the reference IdentityMap has issues. We don't expect to have back
            // references to the not_mapped_symbol anyway, so it's fine.
            let back_reference =
                SerializerReference::back_reference((*(*this).serializer).num_back_refs.wrapping_sub(1) as u32);
            SerializerReferenceMap::add(
                Serializer::reference_map((*this).serializer),
                (*this).object.deref_heap_object(),
                back_reference,
            );
            // DCHECK_EQ(*object, *serializer->back_refs[back_reference.back_ref_index()]);
            // DCHECK_EQ(back_reference.back_ref_index(), serializer->reference_map() ->lookup_reference(object)
            //     ->back_ref_index());
        }
    }

    pub unsafe fn serialize_backing_store(
        this: *mut Self,
        backing_store: *mut rt::c_void,
        byte_length: u32,
        max_byte_length: Maybe<u32>,
    ) -> u32 {
        let reference_ptr =
            SerializerReferenceMap::lookup_backing_store(Serializer::reference_map((*this).serializer), backing_store);
        // Serialize the off-heap backing store.
        if !reference_ptr.is_null() {
            return (*reference_ptr).off_heap_backing_store_index();
        }
        if max_byte_length.is_just() {
            SnapshotByteSink::put(
                (*this).sink,
                SerializerDeserializer::OFF_HEAP_RESIZABLE_BACKING_STORE,
                c"Off-heap resizable backing store".as_ptr(),
            );
        } else {
            SnapshotByteSink::put(
                (*this).sink,
                SerializerDeserializer::OFF_HEAP_BACKING_STORE,
                c"Off-heap backing store".as_ptr(),
            );
        }
        SnapshotByteSink::put_uint32((*this).sink, byte_length, c"length".as_ptr());
        if max_byte_length.is_just() {
            SnapshotByteSink::put_uint32(
                (*this).sink,
                Maybe::from_just(&raw const max_byte_length),
                c"max length".as_ptr(),
            );
        }
        SnapshotByteSink::put_raw(
            (*this).sink,
            backing_store as *const u8,
            byte_length as usize,
            c"BackingStore".as_ptr(),
        );
        rt::dcheck!(0 != (*(*this).serializer).seen_backing_stores_index);
        let v = (*(*this).serializer).seen_backing_stores_index;
        (*(*this).serializer).seen_backing_stores_index = v.wrapping_add(1);
        let reference = SerializerReference::off_heap_backing_store_reference(v);
        // Mark this backing store as already serialized.
        SerializerReferenceMap::add_backing_store(
            Serializer::reference_map((*this).serializer),
            backing_store,
            reference,
        );
        reference.off_heap_backing_store_index()
    }

    pub unsafe fn serialize_js_typed_array(this: *mut Self) {
        let mut ref_ = SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL;
        let typed_array = cast::<JSTypedArray, HeapObject, _, Tagged<JSTypedArray>>((*this).object.deref_heap_object());
        if !JSTypedArray::is_on_heap(typed_array.arrow())
            && !JSArrayBufferView::is_detached_or_out_of_bounds(typed_array.arrow() as *const JSArrayBufferView)
        {
            // Explicitly serialize the backing store now.
            let buffer = cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(JSArrayBufferView::buffer(
                typed_array.arrow() as *const JSArrayBufferView,
            ));
            // We cannot store byte_length or max_byte_length larger than uint32
            // range in the snapshot.
            let byte_length_size = JSArrayBuffer::get_byte_length(buffer.arrow());
            check_le!(
                byte_length_size,
                u32::MAX as usize,
                c"byte_length_size <= size_t{std::numeric_limits<uint32_t>::max()}"
            );
            let byte_length = byte_length_size as u32;
            let mut max_byte_length = nothing_2();
            if *ResizableFlag::to_ref(&JSArrayBuffer::is_resizable_by_js(buffer.arrow())) {
                check_le_4!(
                    JSArrayBuffer::max_byte_length(buffer.arrow()),
                    u32::MAX,
                    c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()"
                );
                max_byte_length = just(JSArrayBuffer::max_byte_length(buffer.arrow()) as u32);
            }
            let byte_offset = JSArrayBufferView::byte_offset(typed_array.arrow() as *const JSArrayBufferView);
            // We need to calculate the backing store from the data pointer
            // because the ArrayBuffer may already have been serialized.
            let backing_store =
                (JSTypedArray::data_ptr(typed_array.arrow()) as usize).wrapping_sub(byte_offset) as *mut rt::c_void;
            ref_ = Self::serialize_backing_store(this, backing_store, byte_length, max_byte_length);
        }
        Self::serialize_object(this);
        SnapshotByteSink::put_uint30((*this).sink, ref_, c"BackingStoreRef".as_ptr());
    }

    pub unsafe fn serialize_js_array_buffer(this: *mut Self) {
        let mut ref_ = SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL;
        let buffer = cast::<JSArrayBuffer, HeapObject, _, Tagged<JSArrayBuffer>>((*this).object.deref_heap_object());
        // We cannot store byte_length or max_byte_length larger than uint32 range
        // in the snapshot.
        let byte_length_size = JSArrayBuffer::get_byte_length(buffer.arrow());
        check_le_4!(byte_length_size, u32::MAX, c"byte_length_size <= std::numeric_limits<uint32_t>::max()");
        let byte_length = byte_length_size as u32;
        let mut max_byte_length = nothing_2();
        if *ResizableFlag::to_ref(&JSArrayBuffer::is_resizable_by_js(buffer.arrow())) {
            check_le_4!(
                JSArrayBuffer::max_byte_length(buffer.arrow()),
                u32::MAX,
                c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()"
            );
            max_byte_length = just(JSArrayBuffer::max_byte_length(buffer.arrow()) as u32);
        }
        // Only serialize non-empty backing stores.
        if !JSArrayBuffer::is_empty(buffer.arrow()) {
            ref_ = Self::serialize_backing_store(
                this,
                JSArrayBuffer::backing_store(buffer.arrow()),
                byte_length,
                max_byte_length,
            );
        }
        Self::serialize_object(this);
        SnapshotByteSink::put_uint30((*this).sink, ref_, c"BackingStoreRef".as_ptr());
    }

    pub unsafe fn serialize_native_context(this: *mut Self) {
        let context = cast::<Context, HeapObject, _, Tagged<Context>>((*this).object.deref_heap_object());
        let saved_next_context_link = Context::next_context_link(context.arrow());
        Context::set_next_context_link(
            context.arrow(),
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value().base.base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        Self::serialize_object(this);
        Context::set_next_context_link(
            context.arrow(),
            saved_next_context_link,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn serialize_external_string(this: *mut Self) {
        // For external strings with known resources, their resource slots are
        // serialized via VisitCppHeapPointer. For the rest we serialize them to
        // look like ordinary sequential strings.
        let string = cast::<ExternalString, HeapObject, _, Handle<ExternalString>>((*this).object);
        let resource = ExternalString::resource(string.arrow().arrow(), Self::isolate(this)) as usize;
        check_4!(resource, c"resource");
        let mut reference = ExternalReferenceEncoderValue::new();
        if Maybe::to(
            &ExternalReferenceEncoder::try_encode(
                &raw const (*(*this).serializer).external_reference_encoder,
                resource,
            ),
            &raw mut reference,
        ) {
            rt::dcheck!(reference.is_from_api());
            Self::serialize_object(this);
        } else {
            Self::serialize_external_string_as_sequential_string(this);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize_external_string_as_sequential_string(this: *mut Self) {
        // Instead of serializing this as an external string, we serialize
        // an imaginary sequential string with the same content.
        rt::dcheck!(is_external_string_heap_object((*this).object.deref_heap_object()));
        let string =
            DirectHandle::from_handle(cast::<ExternalString, HeapObject, _, Handle<ExternalString>>((*this).object));
        let length = String::length(string.arrow().arrow().arrow() as *const String);
        let one_byte = is_external_one_byte_string_heap_object((*this).object.deref_heap_object());
        let content: *const u8 = if one_byte {
            let ext_resource = ExternalOneByteString::resource(
                cast::<ExternalOneByteString, ExternalString, _, DirectHandle<ExternalOneByteString>>(string)
                    .arrow()
                    .arrow()
                    .arrow(),
            );
            let _cmp = cmp_eq_impl_u32(length, ExternalOneByteStringResource::length(ext_resource));
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ExternalOneByteStringResource::data(ext_resource) as *const u8
        } else {
            let ext_resource = ExternalTwoByteString::resource(
                cast::<ExternalTwoByteString, ExternalString, _, DirectHandle<ExternalTwoByteString>>(string)
                    .arrow()
                    .arrow()
                    .arrow(),
            );
            let _cmp = cmp_eq_impl_u32(length, ExternalStringResource::length(ext_resource));
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ExternalStringResource::data(ext_resource) as *const u8
        };
        Self::serialize_string_as_sequential_string(this, one_byte, length, content);
    }

    pub unsafe fn serialize_sliced_string_as_sequential_string(this: *mut Self) {
        // Instead of serializing this as a sliced string, we serialize an imaginary
        // sequential string with the same content, so that it does not depend on its
        // parent.
        rt::dcheck!(is_sliced_string_heap_object((*this).object.deref_heap_object()));
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(FlatContent);
        String::get_flat_content(
            &raw mut flat,
            cast::<String, HeapObject, _, Tagged<String>>((*this).object.deref_heap_object()).arrow(),
            &raw const no_gc,
        );
        // DCHECK(flat.is_flat());
        let length = FlatContent::length(&raw const flat);
        if FlatContent::is_one_byte(&raw const flat) {
            Self::serialize_string_as_sequential_string(
                this,
                true,
                length,
                FlatContent::to_one_byte_vector(&raw const flat).begin(),
            );
            return;
        }
        let chars = FlatContent::to_uc16_vector(&raw const flat);
        if String::is_one_byte(chars.begin(), length) {
            // The parent of the slice is two-byte, but its contents are one-byte, so
            // serialize a one-byte string (which is also what copying them would
            // create).
            let mut one_byte = rt::room!(UniqueArray<u8>);
            UniqueArray::new_for_overwrite(&raw mut one_byte, length as usize);
            let _one_byte = rt::guard(&raw mut one_byte);
            copy_chars_u16_u8(<UniqueArray<u8>>::begin_u8(&raw const one_byte), chars.begin(), length as usize);
            Self::serialize_string_as_sequential_string(
                this,
                true,
                length,
                <UniqueArray<u8>>::begin_u8(&raw const one_byte),
            );
            return;
        }
        Self::serialize_string_as_sequential_string(this, false, length, chars.begin() as *const u8);
    }

    pub unsafe fn serialize_string_as_sequential_string(
        this: *mut Self,
        one_byte: bool,
        length: u32,
        content: *const u8,
    ) {
        let roots = ReadOnlyRoots::from_isolate(Self::isolate(this));
        let string = DirectHandle::from_handle(cast::<String, HeapObject, _, Handle<String>>((*this).object));
        let mut map = <Tagged<Map>>::new();
        // Find the map and size for the imaginary sequential string.
        let internalized = is_internalized_string_heap_object((*this).object.deref_heap_object());
        let content_size: i32;
        let allocation_size: i32;
        if one_byte {
            Tagged::assign::<ReadOnly<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
                &raw mut map,
                if internalized { roots.internalized_one_byte_string_map() } else { roots.seq_one_byte_string_map() },
            );
            allocation_size = SeqOneByteString::size_for(length as i32);
            content_size = (length as i32).wrapping_mul(CHAR_SIZE);
        } else {
            Tagged::assign::<ReadOnly<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(
                &raw mut map,
                if internalized { roots.internalized_two_byte_string_map() } else { roots.seq_two_byte_string_map() },
            );
            allocation_size = SeqTwoByteString::size_for(length as i32);
            content_size = (length as i32).wrapping_mul(SHORT_SIZE);
        }
        let space = SnapshotSpace::Old;
        Self::serialize_prologue(this, space, allocation_size, map);
        // Output the rest of the imaginary string.
        let bytes_to_output = allocation_size.wrapping_sub(size_of::<HeapObject>() as i32);
        rt::dcheck!(is_aligned_i32_i32(bytes_to_output, TAGGED_SIZE));
        let slots_to_output = bytes_to_output >> TAGGED_SIZE_LOG2;
        // Output raw data header. Do not bother with common raw length cases here.
        SnapshotByteSink::put((*this).sink, SerializerDeserializer::VARIABLE_RAW_DATA, c"RawDataForString".as_ptr());
        SnapshotByteSink::put_uint30((*this).sink, slots_to_output as u32, c"length".as_ptr());
        // Serialize string header (except for map).
        const { assert!(offset_of!(SeqString, base.base.raw_hash_field) == size_of::<HeapObject>()) };
        const {
            assert!(
                offset_of!(SeqString, base.length)
                    == offset_of!(SeqString, base.base.raw_hash_field) + size_of::<u32>()
            )
        };
        const { assert!(size_of::<SeqString>() == size_of::<HeapObject>() + size_of::<u32>() + size_of::<u32>()) };
        SnapshotByteSink::put_uint32(
            (*this).sink,
            Name::raw_hash_field(string.arrow().arrow().arrow() as *const Name),
            c"StringHash".as_ptr(),
        );
        SnapshotByteSink::put_uint32((*this).sink, length, c"StringLength".as_ptr());
        // Serialize string content.
        SnapshotByteSink::put_raw((*this).sink, content, content_size as usize, c"StringContent".as_ptr());
        // Since the allocation size is rounded up to object alignment, there
        // maybe left-over bytes that need to be padded.
        let padding_size =
            (allocation_size as usize).wrapping_sub(size_of::<SeqString>()).wrapping_sub(content_size as usize);
        rt::dcheck!(0 <= padding_size && padding_size < OBJECT_ALIGNMENT as usize);
        for _ in 0..padding_size {
            SnapshotByteSink::put((*this).sink, 0, c"StringPadding".as_ptr());
        }
    }

    pub unsafe fn serialize(this: *mut Self, slot_type: SerializerDeserializerSlotType) {
        rt::scoped!(RecursionScope, recursion = RecursionScope::new((*this).serializer));
        let raw = (*this).object.deref_heap_object();
        // Defer objects as "pending" if they cannot be serialized now, or if we
        // exceed a certain recursion depth. Some objects cannot be deferred.
        let should_defer = RecursionScope::exceeds_maximum(&raw const recursion)
            || Serializer::must_be_deferred((*this).serializer, raw);
        if should_defer && SerializerDeserializer::can_be_deferred(raw, slot_type) {
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Deferring heap object: ".as_ptr(), rt::va!());
                short_print((*this).object.deref_heap_object().base, *stdout.p());
                printf(c"\n".as_ptr(), rt::va!());
            }
            // Deferred objects are considered "pending".
            Serializer::register_object_is_pending((*this).serializer, raw);
            Serializer::put_pending_forward_reference(
                (*this).serializer,
                IdentityMapDefaultAllocationPolicy::find_tagged(
                    &raw const (*(*this).serializer).forward_refs_per_pending_object,
                    TaggedObject::from_tagged_impl(raw.base),
                ),
            );
            Serializer::queue_deferred_object((*this).serializer, raw);
            return;
        } else if V8_FLAGS.trace_serializer.to_value() && RecursionScope::exceeds_maximum(&raw const recursion) {
            printf(
                c" Exceeding max recursion depth by %d for: ".as_ptr(),
                rt::va!(RecursionScope::exceeds_maximum_by(&raw const recursion)),
            );
            short_print((*this).object.deref_heap_object().base, *stdout.p());
            printf(c"\n".as_ptr(), rt::va!());
        }
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding heap object: ".as_ptr(), rt::va!());
            short_print((*this).object.deref_heap_object().base, *stdout.p());
            printf(c"\n".as_ptr(), rt::va!());
        }
        let instance_type = Map::instance_type(HeapObject::map((*this).object.arrow_heap_object().arrow()).arrow());
        if is_external_string(instance_type) {
            Self::serialize_external_string(this);
            return;
        }
        if is_sliced_string(instance_type)
            && Serializer::dyn_serialize_sliced_strings_as_sequential_strings((*this).serializer)
        {
            Self::serialize_sliced_string_as_sequential_string(this);
            return;
        }
        if is_js_typed_array(instance_type) {
            Self::serialize_js_typed_array(this);
            return;
        }
        if is_js_array_buffer(instance_type) {
            Self::serialize_js_array_buffer(this);
            return;
        }
        if is_native_context(instance_type) {
            Self::serialize_native_context(this);
            return;
        }
        if is_script(instance_type) {
            // Clear cached line ends & compiled lazy function positions.
            Script::set_line_ends(
                cast::<Script, HeapObject, _, Handle<Script>>((*this).object).arrow().arrow(),
                TaggedUnion::from_tagged_smi(Smi::zero()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Script::set_compiled_lazy_function_positions(
                cast::<Script, HeapObject, _, Handle<Script>>((*this).object).arrow().arrow(),
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(Self::isolate(this)).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        rt::dcheck!(!is_free_space_or_filler((*this).object.deref_heap_object()));
        Self::serialize_object(this);
    }
}

pub unsafe fn get_snapshot_space(isolate: *mut Isolate, object: TaggedHeapObject) -> SnapshotSpace {
    if ReadOnlyHeap::contains_heap_object(object) {
        SnapshotSpace::ReadOnlyHeap
    } else {
        let heap_space = BasePage::owner_identity(MutablePage::from_heap_object(isolate, object) as *const BasePage);
        // Large code objects are not supported and cannot be expressed by
        // SnapshotSpace.
        rt::dcheck!(!matches!(heap_space, AllocationSpace::CODE_LO_SPACE));
        match heap_space {
            // Young generation objects are tenured, as objects that have survived
            // until snapshot building probably deserve to be considered 'old'.
            // Large objects (young and old) are encoded as simply 'old' snapshot
            // objects, as "normal" objects vs large objects is a heap implementation
            // detail and isn't relevant to the snapshot.
            // Shared objects are currently encoded as 'old' snapshot objects. This
            // basically duplicates shared heap objects for each isolate again.
            AllocationSpace::OLD_SPACE
            | AllocationSpace::NEW_SPACE
            | AllocationSpace::NEW_LO_SPACE
            | AllocationSpace::LO_SPACE
            | AllocationSpace::SHARED_SPACE
            | AllocationSpace::SHARED_LO_SPACE => SnapshotSpace::Old,
            AllocationSpace::CODE_SPACE => SnapshotSpace::Code,
            AllocationSpace::TRUSTED_SPACE | AllocationSpace::TRUSTED_LO_SPACE => SnapshotSpace::Trusted,
            // Shared objects are currently encoded as 'trusteds' snapshot objects.
            // This basically duplicates shared trusted heap objects for each isolate
            // again.
            AllocationSpace::SHARED_TRUSTED_SPACE | AllocationSpace::SHARED_TRUSTED_LO_SPACE => SnapshotSpace::Trusted,
            AllocationSpace::CODE_LO_SPACE | AllocationSpace::RO_SPACE => unreachable!(),
        }
    }
}

impl SerializerObjectSerializer {
    pub unsafe fn serialize_object(this: *mut Self) {
        let map = HeapObject::map((*this).object.arrow_heap_object().arrow());
        let size = HeapObject::size_from_map((*this).object.arrow_heap_object().arrow(), map);
        let space = get_snapshot_space(Self::isolate(this), (*this).object.deref_heap_object());
        Self::serialize_prologue(this, space, size, map);
        // Serialize the rest of the object.
        check_eq!(0, (*this).bytes_processed_so_far, c"0 == bytes_processed_so_far_");
        (*this).bytes_processed_so_far = TAGGED_SIZE;
        Self::serialize_content(this, map, size);
    }

    /// This function outputs or skips the raw data between the last pointer and
    /// up to the current position.
    pub unsafe fn serialize_content(this: *mut Self, map: Tagged<Map>, size: i32) {
        let raw = (*this).object.deref_heap_object();
        // Iterate references first.
        visit_object_body_map(Self::isolate(this), map, raw, this as *mut ObjectVisitor);
        // Then output data payload, if any.
        Self::output_raw_data(this, raw.address().wrapping_add(size as usize));
    }

    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers_compressed_maybe_object_slot(
            this,
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }

    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let _scope = rt::scoped(HandleScope::new(Self::isolate(this)));
        let cage_base = PtrComprCageBase::from_isolate(Self::isolate(this));
        let mut current = start;
        while current.base.lt(end.base) {
            while current.base.lt(end.base) && current.load_with_cage_base(cage_base).base.is_smi() {
                SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut current.base);
            }
            if current.base.lt(end.base) {
                Self::output_raw_data(this, current.base.address());
            }
            // TODO(ishell): Revisit this change once we stick to 32-bit compressed
            // tagged values.
            while current.base.lt(end.base) && current.load_with_cage_base(cage_base).base.is_cleared_weak() {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::CLEARED_WEAK_REFERENCE,
                    c"ClearedWeakReference".as_ptr(),
                );
                (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut current.base);
            }
            let mut current_contents = TaggedHeapObject::new();
            let mut reference_type = HeapObjectReferenceType::WEAK;
            while current.base.lt(end.base)
                && TaggedImpl::get_heap_object_with_result_and_reference_type(
                    &current.load_with_cage_base(cage_base).base,
                    &raw mut current_contents,
                    &raw mut reference_type,
                )
            {
                // Write a weak prefix if we need it. This has to be done before the
                // potential pending object serialization.
                if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                    SnapshotByteSink::put((*this).sink, SerializerDeserializer::WEAK_PREFIX, c"WeakReference".as_ptr());
                }
                let obj = handle::<HeapObject, TaggedHeapObject>(current_contents, Self::isolate(this));
                if Serializer::serialize_pending_object((*this).serializer, obj.deref_heap_object()) {
                    (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                    SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut current.base);
                    continue;
                }
                let mut root_index = RootIndex::UndefinedValue;
                // Compute repeat count and write repeat prefix if applicable.
                // Repeats are not subject to the write barrier so we can only use
                // immortal immovable root members. In practice we're most likely to only
                // repeat smaller root indices, so we limit the root index to 256 to keep
                // decoding simple.
                const { assert!(255 <= RootIndex::LAST_IMMORTAL_IMMOVABLE_ROOT as i32) };
                let mut repeat_end = current.base.add::<{ SLOT_DATA_SIZE_U32 }>(1);
                if repeat_end.base.lt(end.base)
                    && RootIndexMap::lookup(
                        Serializer::root_index_map((*this).serializer),
                        obj.deref_heap_object(),
                        &raw mut root_index,
                    )
                    && root_index as u32 <= 255
                    && current.load_with_cage_base(cage_base).base.eq(repeat_end.load_with_cage_base(cage_base).base)
                    && matches!(reference_type, HeapObjectReferenceType::STRONG)
                {
                    rt::dcheck!(!HeapLayout::in_young_generation_heap_object(obj.deref_heap_object()));
                    while repeat_end.base.lt(end.base)
                        && repeat_end
                            .load_with_cage_base(cage_base)
                            .base
                            .eq(current.load_with_cage_base(cage_base).base)
                    {
                        SlotBase::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut repeat_end.base, 0);
                    }
                    let repeat_count = repeat_end.base.sub::<{ SLOT_DATA_SIZE_U32 }>(current.base) as i32;
                    current = repeat_end;
                    (*this).bytes_processed_so_far =
                        (*this).bytes_processed_so_far.wrapping_add(repeat_count.wrapping_mul(TAGGED_SIZE));
                    Serializer::put_repeat_root((*this).serializer, repeat_count, root_index);
                } else {
                    (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                    SlotBase::inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut current.base);
                    Serializer::serialize_object((*this).serializer, obj, SerializerDeserializerSlotType::AnySlot);
                }
            }
        }
    }

    // DCHECK(!host->has_instruction_stream());
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    /// All of these visitor functions are unreachable since we don't serialize
    /// InstructionStream objects anymore.
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    pub unsafe fn visit_external_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    pub unsafe fn visit_internal_reference(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    pub unsafe fn visit_off_heap_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        unreachable!()
    }

    pub unsafe fn output_external_reference(
        this: *mut Self,
        mut target: usize,
        target_size: i32,
        sandboxify: bool,
        tag: ExternalPointerTag,
    ) {
        rt::dcheck!(target_size as i128 <= size_of::<usize>() as i128); // Must fit in Address.
        rt::dcheck!(true);
        rt::dcheck!(!sandboxify || (tag != EXTERNAL_POINTER_NULL_TAG || target == NULL_ADDRESS));
        let mut encoded_reference = ExternalReferenceEncoderValue::new();
        let encoded_successfully: bool =
            if Serializer::allow_unknown_external_references_for_testing((*this).serializer) {
                Maybe::to(
                    &Serializer::try_encode_external_reference((*this).serializer, target),
                    &raw mut encoded_reference,
                )
            } else {
                encoded_reference = Serializer::encode_external_reference((*this).serializer, target);
                true
            };
        if !encoded_successfully {
            // In this case the serialized snapshot will not be used in a different
            // Isolate and thus the target address will not change between
            // serialization and deserialization. We can serialize seen external
            // references verbatim.
            check!(
                Serializer::allow_unknown_external_references_for_testing((*this).serializer),
                c"serializer_->allow_unknown_external_references_for_testing()"
            );
            check!(is_aligned_i32_i32(target_size, TAGGED_SIZE), c"IsAligned(target_size, kTaggedSize)");
            check_le_2!(
                target_size,
                SerializerDeserializer::FIXED_RAW_DATA_COUNT * TAGGED_SIZE,
                c"target_size <= kFixedRawDataCount * kTaggedSize"
            );
            if sandboxify {
                let _cmp = cmp_eq_impl_i32(target_size, SYSTEM_POINTER_SIZE);
                rt::check!(_cmp, v8_fatal, c"target_size == kSystemPointerSize");
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE,
                    c"SandboxedRawReference".as_ptr(),
                );
                SnapshotByteSink::put_raw(
                    (*this).sink,
                    &raw mut target as *const u8,
                    target_size as usize,
                    c"raw pointer".as_ptr(),
                );
            } else {
                // Encode as FixedRawData instead of RawExternalReference as the target
                // may be less than SYSTEM_POINTER_SIZE large.
                let size_in_tagged = target_size >> TAGGED_SIZE_LOG2;
                SnapshotByteSink::put(
                    (*this).sink,
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        size_in_tagged,
                    ),
                    c"FixedRawData".as_ptr(),
                );
                SnapshotByteSink::put_raw(
                    (*this).sink,
                    &raw mut target as *const u8,
                    target_size as usize,
                    c"raw pointer".as_ptr(),
                );
            }
        } else if sandboxify
            && Serializer::dyn_serialize_trusted_external_reference((*this).serializer, encoded_reference, tag)
        {
            return;
        } else if encoded_reference.is_from_api() {
            if sandboxify {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::SANDBOXED_API_REFERENCE,
                    c"SandboxedApiRef".as_ptr(),
                );
            } else {
                SnapshotByteSink::put((*this).sink, SerializerDeserializer::API_REFERENCE, c"ApiRef".as_ptr());
            }
            SnapshotByteSink::put_uint30((*this).sink, encoded_reference.index(), c"reference index".as_ptr());
        } else {
            if sandboxify {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE,
                    c"SandboxedExternalRef".as_ptr(),
                );
            } else {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::EXTERNAL_REFERENCE,
                    c"ExternalRef".as_ptr(),
                );
            }
            SnapshotByteSink::put_uint30((*this).sink, encoded_reference.index(), c"reference index".as_ptr());
        }
        if sandboxify {
            SnapshotByteSink::put_uint30((*this).sink, tag as u32, c"external pointer tag".as_ptr());
        }
    }

    pub unsafe fn visit_cpp_heap_pointer(this: *mut Self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        // If necessary, output any raw data preceding this slot.
        Self::output_raw_data(this, slot.base.address());
        if is_external_string_heap_object((*this).object.deref_heap_object()) {
            // API-registered resource (other external strings are serialized as
            // sequential strings, see serialize_external_string()); emit its index.
            let resource = ExternalString::resource(
                cast::<ExternalString, HeapObject, _, Tagged<ExternalString>>((*this).object.deref_heap_object())
                    .arrow(),
                Self::isolate(this),
            ) as usize;
            check_4!(resource, c"resource");
            let reference = Serializer::encode_external_reference((*this).serializer, resource);
            rt::dcheck!(reference.is_from_api());
            // Untrusted sections refer to it through the trusted section instead, like
            // for external pointers.
            if !Serializer::serialize_trusted_external_string_resource((*this).serializer, reference) {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::EXTERNAL_STRING_RESOURCE,
                    c"ExternalStringResource".as_ptr(),
                );
                SnapshotByteSink::put_uint30(
                    (*this).sink,
                    reference.index(),
                    c"external string resource index".as_ptr(),
                );
            }
            (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(CPP_HEAP_POINTER_SLOT_SIZE);
            return;
        }
        // Currently there's only very limited support for CppHeapPointerSlot
        // serialization.
        //
        // We serialize the slot as initialized-but-unused slot.  The actual API
        // wrapper serialization is implemented in
        // `ContextSerializer::serialize_api_wrapper_fields()`.
        rt::dcheck!(
            is_js_api_wrapper_object_map(HeapObject::map((*this).object.arrow_heap_object().arrow()))
                || is_native_context_heap_object((*this).object.deref_heap_object())
                || is_cpp_gc_managed_base_heap_object((*this).object.deref_heap_object())
                || is_embedder_data_array((*this).object.deref_heap_object())
        );
        const { assert!(CPP_HEAP_POINTER_SLOT_SIZE % TAGGED_SIZE == 0) };
        SnapshotByteSink::put(
            (*this).sink,
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                CPP_HEAP_POINTER_SLOT_SIZE >> TAGGED_SIZE_LOG2,
            ),
            c"FixedRawData".as_ptr(),
        );
        SnapshotByteSink::put_raw(
            (*this).sink,
            NULL_CPP_HEAP_POINTER_STATIC.p() as *const u8,
            CPP_HEAP_POINTER_SLOT_SIZE as usize,
            c"empty cpp heap pointer handle".as_ptr(),
        );
        (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(CPP_HEAP_POINTER_SLOT_SIZE);
    }

    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let instance_type = Map::instance_type(HeapObject::map((*this).object.arrow_heap_object().arrow()).arrow());
        if is_foreign(instance_type)
            || is_js_external_object(instance_type)
            || is_accessor_info(instance_type)
            || is_interceptor_info(instance_type)
            || is_function_template_info(instance_type)
            || is_js_array_buffer(instance_type)
            || is_external_string(instance_type)
        {
            // If necessary, output any raw data preceding this slot.
            Self::output_raw_data(this, slot.base.address());
            let handle = slot.relaxed_load_handle();
            let table = IsolateForSandbox::get_external_pointer_table_for(
                &mut IsolateForSandbox::new(Self::isolate(this)),
                slot.tag_range(),
            ) as *const ExternalPointerTable;
            let value = ExternalPointerTable::get(table, handle, slot.tag_range());
            // We need to load the actual tag from the table here since the slot may
            // use a generic tag (e.g. kAnyExternalPointerTag) if the concrete tag is
            // unknown by the visitor (for example the case for Foreigns).
            let tag = ExternalPointerTable::get_tag(table, handle);
            if slot.tag_range().eq(CppHeapPointerTagRange::new(EXTERNAL_STRING_RESOURCE_DATA_TAG))
                || slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
            {
                // resource_data is initialized in post_process_external_string, and
                // extension in post_process_new_js_receiver. Serializing them as null also
                // keeps the snapshot deterministic, as both hold values that are only
                // meaningful within the serializing isolate. They are written as raw
                // data, so that they need no external reference.
                const { assert!(EXTERNAL_POINTER_SLOT_SIZE % TAGGED_SIZE == 0) };
                SnapshotByteSink::put(
                    (*this).sink,
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        EXTERNAL_POINTER_SLOT_SIZE >> TAGGED_SIZE_LOG2,
                    ),
                    c"FixedRawData".as_ptr(),
                );
                SnapshotByteSink::put_raw(
                    (*this).sink,
                    NULL_EXTERNAL_POINTER_STATIC.p() as *const u8,
                    EXTERNAL_POINTER_SLOT_SIZE as usize,
                    c"null external pointer".as_ptr(),
                );
            } else {
                let sandboxify = true;
                Self::output_external_reference(this, value, SYSTEM_POINTER_SIZE, sandboxify, tag);
            }
            (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(EXTERNAL_POINTER_SLOT_SIZE);
        } else {
            // Serialization of external references in other objects is handled
            // elsewhere or not supported.
            // See ContextSerializer::serialize_object_with_embedder_fields().
            // DCHECK(InstanceTypeChecker::is_js_object(instance_type) && Cast<JSObject>(host)->get_embedder_field_count() > 0);
        }
    }

    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        // If the slot is empty (i.e. contains a null handle), then we can just skip
        // it since in that case the correct action is to encode the null handle as
        // raw data, which will automatically happen if the slot is skipped here.
        if slot.is_empty() {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::output_raw_data(this, slot.base.address());
        // The slot must be properly initialized at this point, so will always contain
        // a reference to a HeapObject.
        let slot_value = Handle::<HeapObject>::with_object_heap_object(
            cast::<HeapObject, Object, _, _>(TrustedPointerSlot::load(
                &raw const slot,
                IsolateForSandbox::new(Self::isolate(this)),
            )),
            Self::isolate(this),
        );
        check!(is_heap_object_heap_object(slot_value.deref_heap_object()), c"IsHeapObject(*slot_value)");
        (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TRUSTED_POINTER_SIZE);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        check!(
            !Serializer::serialize_pending_object((*this).serializer, slot_value.deref_heap_object()),
            c"!serializer_->SerializePendingObject(*slot_value)"
        );
        SnapshotByteSink::put((*this).sink, SerializerDeserializer::TRUSTED_POINTER_PREFIX, c"TrustedPointer".as_ptr());
        Serializer::serialize_object((*this).serializer, slot_value, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        // These fields only exist on the ExposedTrustedObject class, and they are
        // located directly after the Map word.
        // DCHECK_EQ(bytes_processed_so_far, offsetof(ExposedTrustedObject, self_trusted_pointer));
        // Nothing to do here. We already emitted the INITIALIZE_SELF_TRUSTED_POINTER
        // after processing the Map word in serialize_prologue.
        (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TRUSTED_POINTER_SIZE);
    }

    pub unsafe fn visit_protected_pointer(this: *mut Self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        sbxcheck!(outside_sandbox(host.base.address()), c"OutsideSandbox(host.address())");
        let content = slot.base.load_with_cage_base(PtrComprCageBase::from_isolate(Self::isolate(this)));
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if is_smi_object(content) {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::output_raw_data(this, slot.base.base.address());
        let object = Handle::<HeapObject>::with_object_heap_object(
            cast::<HeapObject, Object, _, _>(content),
            Self::isolate(this),
        );
        (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        check!(
            !Serializer::serialize_pending_object((*this).serializer, object.deref_heap_object()),
            c"!serializer_->SerializePendingObject(*object)"
        );
        SnapshotByteSink::put(
            (*this).sink,
            SerializerDeserializer::PROTECTED_POINTER_PREFIX,
            c"ProtectedPointer".as_ptr(),
        );
        Serializer::serialize_object((*this).serializer, object, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        this: *mut Self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        sbxcheck!(outside_sandbox(host.base.address()), c"OutsideSandbox(host.address())");
        let maybe_content = slot.base.load();
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if maybe_content.base.is_smi() {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        Self::output_raw_data(this, slot.base.base.address());
        if maybe_content.base.is_cleared_weak() {
            SnapshotByteSink::put(
                (*this).sink,
                SerializerDeserializer::CLEARED_WEAK_REFERENCE,
                c"ClearedWeakReference".as_ptr(),
            );
            (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
            return;
        }
        let mut content = TaggedHeapObject::new();
        let mut reference_type = HeapObjectReferenceType::WEAK;
        if TaggedImpl::get_heap_object_with_result_and_reference_type(
            &raw const maybe_content.base,
            &raw mut content,
            &raw mut reference_type,
        ) {
            if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                SnapshotByteSink::put((*this).sink, SerializerDeserializer::WEAK_PREFIX, c"WeakReference".as_ptr());
            }
            let object = handle::<HeapObject, TaggedHeapObject>(content, Self::isolate(this));
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            check!(
                !Serializer::serialize_pending_object((*this).serializer, object.deref_heap_object()),
                c"!serializer_->SerializePendingObject(*object)"
            );
            SnapshotByteSink::put(
                (*this).sink,
                SerializerDeserializer::PROTECTED_POINTER_PREFIX,
                c"ProtectedPointer".as_ptr(),
            );
            Serializer::serialize_object((*this).serializer, object, SerializerDeserializerSlotType::AnySlot);
        }
    }

    pub unsafe fn visit_js_dispatch_table_entry(this: *mut Self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        let jdt = Isolate::js_dispatch_table(Self::isolate(this));
        // If the slot is empty, we will skip it here and then just serialize the
        // null handle as raw data.
        if eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            return;
        }
        (*this).bytes_processed_so_far = (*this)
            .bytes_processed_so_far
            .wrapping_add(round_up_value_i32(JS_DISPATCH_HANDLE_SIZE, TAGGED_SIZE as isize));
        let it = UnorderedMapU32JSDispatchHandle::find_mut_js_dispatch_handle(
            &raw mut (*(*this).serializer).dispatch_handle_map,
            &raw const handle,
        );
        if eq(it, UnorderedMapU32JSDispatchHandle::end_mut(&raw mut (*(*this).serializer).dispatch_handle_map)) {
            let id = UnorderedMapU32JSDispatchHandle::size(&raw const (*(*this).serializer).dispatch_handle_map) as u32;
            *UnorderedMapU32JSDispatchHandle::index_copy_u32(
                &raw mut (*(*this).serializer).dispatch_handle_map,
                &raw const handle,
            ) = id;
            SnapshotByteSink::put(
                (*this).sink,
                SerializerDeserializer::ALLOCATE_JS_DISPATCH_ENTRY,
                c"AllocateJSDispatchEntry".as_ptr(),
            );
            SnapshotByteSink::put_uint30(
                (*this).sink,
                JSDispatchTable::get_parameter_count(jdt, handle) as u32,
                c"ParameterCount".as_ptr(),
            );
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            let code = Handle::with_object(JSDispatchTable::get_code(jdt, handle), Self::isolate(this));
            sbxcheck!(Code::is_builtin(code.arrow().arrow()), c"code->is_builtin()");
            check!(
                !Serializer::serialize_pending_object((*this).serializer, code.deref().base),
                c"!serializer_->SerializePendingObject(*code)"
            );
            Serializer::serialize_object(
                (*this).serializer,
                Handle::from_handle(code),
                SerializerDeserializerSlotType::AnySlot,
            );
        } else {
            SnapshotByteSink::put((*this).sink, SerializerDeserializer::JS_DISPATCH_ENTRY, c"JSDispatchEntry".as_ptr());
            SnapshotByteSink::put_uint30((*this).sink, (*it.arrow()).second, c"EntryID".as_ptr());
        }
    }
}

/// Similar to output_raw_data, but substitutes the given field with the given
/// value instead of reading it from the object.
pub unsafe fn output_raw_with_custom_field(
    sink: *mut SnapshotByteSink,
    object_start: usize,
    mut written_so_far: i32,
    mut bytes_to_write: i32,
    field_offset: i32,
    field_size: i32,
    field_value: *const u8,
) {
    let offset = field_offset.wrapping_sub(written_so_far);
    if 0 <= offset && offset < bytes_to_write {
        sbxcheck_ge!(bytes_to_write, offset.wrapping_add(field_size), c"bytes_to_write >= offset + field_size");
        SnapshotByteSink::put_raw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            offset as usize,
            c"Bytes".as_ptr(),
        );
        SnapshotByteSink::put_raw(sink, field_value, field_size as usize, c"Bytes".as_ptr());
        written_so_far = written_so_far.wrapping_add(offset.wrapping_add(field_size));
        bytes_to_write = bytes_to_write.wrapping_sub(offset.wrapping_add(field_size));
        SnapshotByteSink::put_raw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            bytes_to_write as usize,
            c"Bytes".as_ptr(),
        );
    } else {
        SnapshotByteSink::put_raw(
            sink,
            object_start.wrapping_add(written_so_far as usize) as *mut u8,
            bytes_to_write as usize,
            c"Bytes".as_ptr(),
        );
    }
}

impl SerializerObjectSerializer {
    pub unsafe fn output_raw_data(this: *mut Self, up_to: usize) {
        let object_start = HeapObject::address((*this).object.arrow_heap_object().arrow());
        let base = (*this).bytes_processed_so_far;
        let up_to_offset = up_to.wrapping_sub(object_start) as i32;
        let to_skip = up_to_offset.wrapping_sub((*this).bytes_processed_so_far);
        let bytes_to_output = to_skip;
        sbxcheck!(is_aligned_i32_i32(bytes_to_output, TAGGED_SIZE), c"IsAligned(bytes_to_output, kTaggedSize)");
        let tagged_to_output = bytes_to_output / TAGGED_SIZE;
        (*this).bytes_processed_so_far = (*this).bytes_processed_so_far.wrapping_add(to_skip);
        {
            let _cmp = cmp_ge_impl_i32(to_skip, 0);
            rt::check!(_cmp, v8_fatal, c"to_skip >= 0");
        }
        if bytes_to_output != 0 {
            rt::dcheck!(to_skip == bytes_to_output);
            if tagged_to_output <= SerializerDeserializer::FIXED_RAW_DATA_COUNT {
                SnapshotByteSink::put(
                    (*this).sink,
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        tagged_to_output,
                    ),
                    c"FixedRawData".as_ptr(),
                );
            } else {
                SnapshotByteSink::put(
                    (*this).sink,
                    SerializerDeserializer::VARIABLE_RAW_DATA,
                    c"VariableRawData".as_ptr(),
                );
                SnapshotByteSink::put_uint30((*this).sink, tagged_to_output as u32, c"length".as_ptr());
            }
            if is_shared_function_info_heap_object((*this).object.deref_heap_object()) {
                // The bytecode age field can be changed by GC concurrently.
                let mut field_value: u16 = 0;
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(SharedFunctionInfo, age) as i32,
                    size_of::<u16>() as i32,
                    &raw mut field_value as *const u8,
                );
            } else if is_code_heap_object((*this).object.deref_heap_object()) {
                // The instruction_start field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    Code::INSTRUCTION_START_OFFSET as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    FIELD_VALUE.p() as *const u8,
                );
            } else if is_js_typed_array_heap_object((*this).object.deref_heap_object()) {
                // The external_pointer field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSTypedArray, external_pointer) as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    OUTPUT_RAW_DATA_FIELD_VALUE.p() as *const u8,
                );
            } else if is_js_array_buffer_heap_object((*this).object.deref_heap_object()) {
                // The backing_store field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSArrayBuffer, backing_store) as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE.p() as *const u8,
                );
            } else if is_uncompiled_data_without_preparse_data_with_job((*this).object.deref_heap_object()) {
                // The job field contains a raw pointer that is not valid after
                // deserialization, so write zeros instead.
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    20,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE.p() as *const u8,
                );
            } else if is_uncompiled_data_with_preparse_data_and_job((*this).object.deref_heap_object()) {
                output_raw_with_custom_field(
                    (*this).sink,
                    object_start,
                    base,
                    bytes_to_output,
                    24,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE_2.p() as *const u8,
                );
            } else if is_seq_string_heap_object((*this).object.deref_heap_object()) {
                // SeqStrings may contain padding. Serialize the padding bytes as 0s to
                // make the snapshot content deterministic.
                let sizes = SeqString::get_data_and_padding_sizes(
                    cast::<SeqString, HeapObject, _, Tagged<SeqString>>((*this).object.deref_heap_object()).arrow(),
                );
                let _cmp = cmp_eq_impl_i32(
                    bytes_to_output,
                    sizes.data_size.wrapping_sub(base).wrapping_add(sizes.padding_size),
                );
                rt::check!(_cmp, v8_fatal, c"bytes_to_output == sizes.data_size - base + sizes.padding_size");
                let data_bytes_to_output = sizes.data_size.wrapping_sub(base);
                sbxcheck_ge!(data_bytes_to_output, 0, c"data_bytes_to_output >= 0");
                sbxcheck_ge!(sizes.padding_size, 0, c"sizes.padding_size >= 0");
                SnapshotByteSink::put_raw(
                    (*this).sink,
                    object_start.wrapping_add(base as usize) as *mut u8,
                    data_bytes_to_output as usize,
                    c"SeqStringData".as_ptr(),
                );
                SnapshotByteSink::put_n((*this).sink, sizes.padding_size as usize, 0, c"SeqStringPadding".as_ptr());
            } else {
                if is_scope_info_heap_object((*this).object.deref_heap_object())
                    && ScopeInfo::has_inferred_function_name(
                        cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>((*this).object.deref_heap_object()).arrow(),
                    )
                {
                    let scope_info =
                        cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>((*this).object.deref_heap_object());
                    let inferred_name =
                        TaggedObject::from_tagged_impl(ScopeInfo::inferred_function_name(scope_info.arrow()).base.base);
                    if is_string(inferred_name)
                        && String::length(cast::<String, Object, _, Tagged<String>>(inferred_name).arrow()) > 0
                        && up_to_offset >= ScopeInfo::inferred_function_name_offset(scope_info.arrow())
                    {
                        synchronization_point_test_only!(string_view::of(c"SerializerOutputRawDataScopeInfo"));
                    }
                }
                SnapshotByteSink::put_raw(
                    (*this).sink,
                    object_start.wrapping_add(base as usize) as *mut u8,
                    bytes_to_output as usize,
                    c"Bytes".as_ptr(),
                );
            }
        }
    }
}

/// The instruction_start field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static FIELD_VALUE: rt::Global<[u8; SYSTEM_POINTER_SIZE as usize]> = rt::Global::zeroed();

/// The external_pointer field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static OUTPUT_RAW_DATA_FIELD_VALUE: rt::Global<[u8; SYSTEM_POINTER_SIZE as usize]> = rt::Global::zeroed();

/// The backing_store field contains a raw value that will be
/// recomputed after deserialization, so write zeros to keep the snapshot
/// deterministic.
pub static OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE: rt::Global<[u8; SYSTEM_POINTER_SIZE as usize]> =
    rt::Global::zeroed();

/// The job field contains a raw pointer that is not valid after
/// deserialization, so write zeros instead.
pub static SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE: rt::Global<[u8; SYSTEM_POINTER_SIZE as usize]> =
    rt::Global::zeroed();

pub static SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE_2: rt::Global<[u8; SYSTEM_POINTER_SIZE as usize]> =
    rt::Global::zeroed();

impl ObjectCacheIndexMap {
    pub unsafe fn values(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<FixedArray> {
        if Self::size(this) == 0 {
            return DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let externals = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::size(this) as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw = externals.deref();
        rt::scoped!(IteratableScope<i32, DefaultAllocationPolicy>, it_scope = <IteratableScope<i32, DefaultAllocationPolicy>>::new(&raw mut (*this).map));
        let mut it = IteratableScope::begin(&raw mut it_scope);
        while it.ne(IteratableScope::end(&raw mut it_scope)) {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                raw.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                *it.entry() as u32,
                it.key(),
                DEFAULT_MODE,
            );
            IdentityMapIterator::inc(&raw mut it);
        }
        externals
    }
}

impl Serializer {
    pub unsafe fn serialize_read_only_object_reference(
        this: *mut Self,
        obj: TaggedHeapObject,
        sink: *mut SnapshotByteSink,
    ) -> bool {
        if !HeapLayout::in_read_only_space(obj) {
            return false;
        }
        // For objects on the read-only heap, never serialize the object, but instead
        // create a back reference that encodes the page number as the chunk_index and
        // the aligned offset within the page.
        let address = obj.address();
        let chunk = BasePage::from_address_isolate(Self::isolate(this), address);
        let mut chunk_index: u32 = 0;
        let read_only_space = Heap::read_only_space(Isolate::heap_mut(Self::isolate(this)));
        rt::dcheck!(!ReadOnlySpace::writable(read_only_space));
        let range = ReadOnlySpace::pages(read_only_space);
        for page in rt::values(vector::begin(range).__i, vector::end(range).__i) {
            if chunk == page as *mut BasePage {
                break;
            }
            chunk_index = chunk_index.wrapping_add(1);
        }
        let chunk_offset = BasePage::offset(chunk, address) as u32;
        // DCHECK(is_aligned(chunk_offset, OBJECT_ALIGNMENT));
        rt::dcheck!(chunk_offset < REGULAR_PAGE_SIZE as u32);
        let encoded = (chunk_index << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS)
            | (chunk_offset >> OBJECT_ALIGNMENT_BITS);
        SnapshotByteSink::put(sink, SerializerDeserializer::READ_ONLY_HEAP_REF, c"ReadOnlyHeapRef".as_ptr());
        SnapshotByteSink::put_uint30(sink, encoded, c"ReadOnlyHeapRef".as_ptr());
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
