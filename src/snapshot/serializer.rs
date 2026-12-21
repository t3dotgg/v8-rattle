// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-inl.h, src/snapshot/serializer.cc, src/snapshot/serializer.h

use std::ptr;
use crate::imports::stdout;
use crate::include::v8_internal::{
    ARRAY_BUFFER_EXTENSION_TAG, CppHeapPointerTagRange, EXTERNAL_STRING_RESOURCE_DATA_TAG, ExternalPointerTag,
    NULL_CPP_HEAP_POINTER_STATIC, NULL_EXTERNAL_POINTER_STATIC,
};
use crate::include::v8_maybe::{Maybe, just, nothing};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapU32JSDispatchHandle, eq};
use crate::lib::vector::vector;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::hashmap::{
    DEFAULT_HASH_MAP_CAPACITY, DefaultAllocationPolicy, HashMap,
    TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy,
};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::base::logging::{check, check_4, check_eq, check_le, check_le_2, unreachable, v8_fatal};
use crate::src::base::numerics::safe_conversions::checked_cast_u8_usize;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::{JSDispatchHandle, eq_2};
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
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
use crate::src::copies::base::macros::{is_aligned_i32_i32, is_aligned_usize_isize, round_up_value_i32};
use crate::src::copies::lib::algorithm::partial_sort;
use crate::src::copies::lib::memory::make_unique_code_address_map;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::global_handles::GlobalHandleVector;
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::visit_object::visit_object_body_map;
use crate::src::logging::code_events::{CodeTag, LogEventListener};
use crate::src::logging::log::CodeEventLogger;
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
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_object::{
    HeapObject, is_code_heap_object, is_exposed_trusted_object, is_external_one_byte_string_heap_object,
    is_external_string_heap_object, is_internalized_string_heap_object, is_js_array_buffer_heap_object,
    is_js_function_heap_object, is_js_typed_array_heap_object, is_scope_info_heap_object, is_seq_string_heap_object,
    is_shared_function_info_heap_object, is_string, is_thin_string_heap_object,
    is_uncompiled_data_with_preparse_data_and_job, is_uncompiled_data_without_preparse_data_with_job,
};
use crate::src::objects::instance_type::{
    is_accessor_info, is_external_string, is_foreign, is_function_template_info, is_interceptor_info,
    is_js_array_buffer, is_js_external_object, is_js_typed_array, is_native_context, is_script, is_sliced_string,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::{ExtendedMap, Map, is_extended_map_heap_object, is_meta_map_heap_object};
use crate::src::objects::object_predicates::{is_heap_object_heap_object, is_smi_object};
use crate::src::objects::objects::{CastTraitsCode, Object, VARIABLE_SIZE_SENTINEL, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_inaccessible;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    CppHeapPointerSlot, ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE,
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
use crate::src::objects::tagged_impl::short_print;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, SyncTag};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable};
use crate::src::sandbox::check::{sbxcheck, sbxcheck_eq, sbxcheck_ge};
use crate::src::sandbox::cppheap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;
use crate::src::sandbox::isolate::IsolateForSandbox;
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
use crate::src::utils::allocation::{delete_array, new_array};
use crate::src::utils::identity_map::{IdentityMap, IdentityMapDefaultAllocationPolicy, IteratableScope};
use crate::src::utils::memcopy::copy_chars_u16_u8;
use crate::src::utils::utils::{compute_address_hash, printf};
use crate::src::wasm::wasm_code_manager::WasmCode;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    include::v8_internal::EXTERNAL_POINTER_NULL_TAG, include::v8_internal::NULL_ADDRESS,
    src::base::build_config::REGULAR_PAGE_SIZE, src::common::globals::OBJECT_ALIGNMENT,
    src::objects::heap_object::is_cpp_gc_managed_base_heap_object, src::objects::heap_object::is_embedder_data_array,
    src::objects::heap_object::is_feedback_cell_heap_object, src::objects::heap_object::is_free_space_or_filler,
    src::objects::heap_object::is_map_heap_object, src::objects::heap_object::is_native_context_heap_object,
    src::objects::heap_object::is_sliced_string_heap_object, src::objects::instance_type::is_js_api_wrapper_object_map,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMap {
    pub base: CodeEventLogger,
    pub address_to_name_map: CodeAddressMapNameMap,
}

rt::derives!(CodeAddressMap, base: CodeEventLogger);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAddressMapNameMap {
    pub impl_: HashMap,
}

impl CodeAddressMapNameMap {
    #[inline]
    pub unsafe fn construct(&self) {
        self.impl_.construct(DEFAULT_HASH_MAP_CAPACITY, rt::zeroed!(DefaultAllocationPolicy));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let mut p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::start(&self.impl_);
        while !p.is_null() {
            delete_array::<i8>(p.value.cast());
            p = TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::next(&self.impl_, p);
        }
        self.impl_.destroy();
    }

    #[inline]
    pub unsafe fn insert(&self, code_address: usize, name: Ptr<i8>, name_size: usize) {
        let entry = self.find_or_create_entry(code_address);
        if entry.value.is_null() {
            entry.m().value = Self::copy_name(name, name_size).cast();
        }
    }

    #[inline]
    pub unsafe fn lookup(&self, code_address: usize) -> Ptr<i8> {
        let entry = self.find_entry(code_address);
        if !entry.is_null() { entry.value.cast() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn move_(&self, from: usize, to: usize) {
        if from == to {
            return;
        }
        let from_entry = self.find_entry(from);
        rt::dcheck!(!from_entry.is_null());
        let value = from_entry.value;
        self.remove_entry(from_entry);
        let to_entry = self.find_or_create_entry(to);
        rt::dcheck!(to_entry.value.is_null());
        to_entry.m().value = value;
    }

    #[inline]
    pub unsafe fn copy_name(name: Ptr<i8>, name_size: usize) -> Ptr<i8> {
        let result = new_array::<i8>(name_size.wrapping_add(1));
        for i in 0..name_size {
            let mut c = *name.add(i);
            if c == 0 {
                c = b' ' as i8;
            }
            *result.add(i).m() = c;
        }
        *result.add(name_size).m() = 0;
        result
    }

    #[inline]
    pub unsafe fn find_or_create_entry(
        &self,
        code_address: usize,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup_or_insert_void(
            &self.impl_,
            Ptr::to(&mut Ptr::new(code_address as *mut rt::c_void)),
            compute_address_hash(code_address),
        )
    }

    #[inline]
    pub unsafe fn find_entry(
        &self,
        code_address: usize,
    ) -> Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>> {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::lookup(
            &self.impl_,
            Ptr::to(&mut Ptr::new(code_address as *mut rt::c_void)),
            compute_address_hash(code_address),
        )
    }

    #[inline]
    pub unsafe fn remove_entry(&self, entry: Ptr<TemplateHashMapEntry<Ptr<rt::c_void>, Ptr<rt::c_void>>>) {
        TemplateHashMapImplVoidKeyEqualityMatcherDefaultAllocationPolicy::remove_key(
            &self.impl_,
            entry.key.p(),
            entry.hash(),
        );
    }
}

impl CodeAddressMap {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        CodeEventLogger::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(CODE_ADDRESS_MAP_VTABLE));
        self.address_to_name_map.construct();
        check!(isolate.logger().add_listener(self.base.base.p()), c"isolate->logger()->AddListener(this)");
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CodeAddressMapVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(CODE_ADDRESS_MAP_VTABLE));
        check!(self.isolate.logger().remove_listener(self.base.base.p()), c"isolate_->logger()->RemoveListener(this)");
        self.address_to_name_map.destroy();
        CodeEventLogger::destroy(self);
    }

    #[inline]
    pub unsafe fn code_move_event(&self, from: Tagged<InstructionStream>, to: Tagged<InstructionStream>) {
        self.address_to_name_map.move_(from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn bytecode_move_event(&self, from: Tagged<BytecodeArray>, to: Tagged<BytecodeArray>) {
        self.address_to_name_map.move_(from.base.address(), to.base.address());
    }

    #[inline]
    pub unsafe fn code_disable_opt_event(
        &self,
        code: DirectHandle<AbstractCode>,
        shared: DirectHandle<SharedFunctionInfo>,
    ) {
    }

    #[inline]
    pub unsafe fn lookup(&self, address: usize) -> Ptr<i8> { self.address_to_name_map.lookup(address) }

    #[inline]
    pub unsafe fn log_recorded_buffer_abstract_code(
        &self,
        code: Tagged<AbstractCode>,
        p2: MaybeDirectHandle<SharedFunctionInfo>,
        name: Ptr<i8>,
        length: usize,
    ) {
        self.address_to_name_map.insert(code.base.address(), name, length);
    }

    #[inline]
    pub unsafe fn log_recorded_buffer(&self, code: Ptr<WasmCode>, name: Ptr<i8>, length: usize) { unreachable!() }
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
    pub code_create_event_5: unsafe fn(*mut CodeAddressMap, u8, *const WasmCode, Vector<i8>, string_view, i32, i32),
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        code_create_event_2: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_name(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_create_event_3: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        code_create_event_4: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_shared_function_info_with_line(
                CodeTag::from_raw(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
                rt::same_bytes(p4),
                p5,
                p6,
            )
        },
        code_create_event_5: |p0, p1, p2, p3, p4, p5, p6| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_create_event_wasm_code(
                CodeTag::from_raw(p1),
                Ptr::new(p2),
                p3,
                p4,
                p5,
                p6,
            )
        },
        callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).callback_event(rt::same_bytes(p1), p2)
        },
        getter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).getter_callback_event(rt::same_bytes(p1), p2)
        },
        setter_callback_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).setter_callback_event(rt::same_bytes(p1), p2)
        },
        regexp_code_create_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).regexp_code_create_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        code_move_event: |p0, p1, p2| unsafe { (*p0).code_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        bytecode_move_event: |p0, p1, p2| unsafe { (*p0).bytecode_move_event(rt::same_bytes(p1), rt::same_bytes(p2)) },
        shared_function_info_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).shared_function_info_move_event(p1, p2)
        },
        native_context_move_event: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).native_context_move_event(p1, p2)
        },
        code_moving_gc_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).code_moving_gc_event() },
        code_disable_opt_event: |p0, p1, p2| unsafe {
            (*p0).code_disable_opt_event(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        code_deopt_event: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_deopt_event(
                rt::same_bytes(p1),
                DeoptimizeKind::from_raw(p2),
                p3,
                p4,
            )
        },
        code_dependency_change_event: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut CodeEventLogger).code_dependency_change_event(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        weak_code_clear_event: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).weak_code_clear_event() },
        is_listening_to_code_events: |p0| unsafe { Ptr::new(p0 as *mut CodeEventLogger).is_listening_to_code_events() },
        allows_code_compaction: |p0| unsafe { Ptr::new(p0 as *mut LogEventListener).allows_code_compaction() },
        log_recorded_buffer: |p0, p1, p2, p3, p4| unsafe {
            (*p0).log_recorded_buffer_abstract_code(rt::same_bytes(p1), rt::same_bytes(p2), Ptr::new(p3), p4)
        },
        log_recorded_buffer_2: |p0, p1, p2, p3| unsafe { (*p0).log_recorded_buffer(Ptr::new(p1), Ptr::new(p2), p3) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectCacheIndexMap {
    pub map: IdentityMap<i32, DefaultAllocationPolicy>,
    pub next_index: i32,
}

impl ObjectCacheIndexMap {
    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }

    #[inline]
    pub unsafe fn new(heap: Ptr<Heap>) -> Self {
        Self {
            map: IdentityMap::<i32, DefaultAllocationPolicy>::new(heap, rt::zeroed!(DefaultAllocationPolicy)),
            next_index: 0,
        }
    }

    /// If |obj| is in the map, immediately return true.  Otherwise add it to the
    /// map and return false. In either case set |*index_out| to the index
    /// associated with the map.
    #[inline]
    pub unsafe fn lookup_or_insert(&self, obj: TaggedHeapObject, index_out: Ptr<i32>) -> bool {
        let find_result = self.map.find_or_insert_tagged(TaggedObject::from_tagged_impl(obj.base));
        if !find_result.already_exists {
            let v = self.next_index;
            self.m().next_index = v.wrapping_add(1);
            *find_result.entry.m() = v;
        }
        *index_out.m() = *find_result.entry;
        find_result.already_exists
    }

    #[inline]
    pub unsafe fn size(&self) -> i32 { self.next_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Serializer {
    pub base: SerializerDeserializer,
    /// Used directly by subclasses.
    pub sink: SnapshotByteSink,
    pub isolate: Ptr<Isolate>,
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

rt::derives!(Serializer, base: SerializerDeserializer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursionScope {
    pub serializer: Ptr<Serializer>,
}

impl RecursionScope {
    #[inline]
    pub unsafe fn new(serializer: Ptr<Serializer>) -> Self {
        let this = Self { serializer };
        this.serializer.m().recursion_depth = this.serializer.recursion_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.serializer.m().recursion_depth = self.serializer.recursion_depth.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn exceeds_maximum(&self) -> bool { self.serializer.recursion_depth > Self::MAX_RECURSION_DEPTH }

    #[inline]
    pub unsafe fn exceeds_maximum_by(&self) -> i32 {
        self.serializer.recursion_depth.wrapping_sub(Self::MAX_RECURSION_DEPTH)
    }

    pub const MAX_RECURSION_DEPTH: i32 = 32;
}

impl rt::Destroy for RecursionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursionScope) { RecursionScope::destroy(&*this) }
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
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SERIALIZER_VTABLE));
        rt::dcheck!(self.unresolved_forward_refs == 0);
        self.forward_refs_per_pending_object.destroy();
        self.dispatch_handle_map.destroy_2();
        self.backref_counts.destroy();
        self.backref_locations.destroy();
        self.deferred_objects.destroy();
        self.code_buffer.destroy();
        self.code_address_map.destroy::<(), (), (), ()>();
        self.reference_map.destroy();
        self.sink.destroy();
        SerializerDeserializer::destroy(self);
    }

    #[inline]
    pub unsafe fn payload(&self) -> Ptr<vector<u8, allocator<u8>>> { self.sink.data() }

    #[inline]
    pub unsafe fn reference_map_contains(&self, o: DirectHandle<HeapObject>) -> bool {
        !self.reference_map().lookup_reference_direct_handle(o).is_null()
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn dyn_serialize_deferred_object(&self, obj: Handle_2<HeapObject>) {
        ((*self.p().cast::<Ptr<SerializerVtable>>()).serialize_deferred_object)(self.p().raw(), rt::same_bytes(obj))
    }

    #[inline(always)]
    pub unsafe fn serialize_object_impl(&self, o: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        ((*self.p().cast::<Ptr<SerializerVtable>>()).serialize_object_impl)(
            self.p().raw(),
            rt::same_bytes(o),
            slot_type as i32,
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_serialize_sliced_strings_as_sequential_strings(&self) -> bool {
        ((*self.p().cast::<Ptr<SerializerVtable>>()).serialize_sliced_strings_as_sequential_strings)(self.p().raw())
    }

    /// Whether sliced strings are serialized as sequential strings, so that the
    /// deserialized strings do not depend on their parents.
    #[inline]
    pub unsafe fn serialize_sliced_strings_as_sequential_strings(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn dyn_serialize_read_only_pointers_as_raw_data(&self) -> bool {
        ((*self.p().cast::<Ptr<SerializerVtable>>()).serialize_read_only_pointers_as_raw_data)(self.p().raw())
    }

    /// Whether pointers to read-only objects are written as they are, together
    /// with the raw data around them. That data is read once more when it is
    /// written, so this is only right if no other thread can replace the pointer
    /// meanwhile. The snapshot is written in a safepoint, the code cache isn't.
    #[inline]
    pub unsafe fn serialize_read_only_pointers_as_raw_data(&self) -> bool { false }

    #[inline]
    pub unsafe fn try_encode_external_reference(&self, addr: usize) -> Maybe<ExternalReferenceEncoderValue> {
        self.external_reference_encoder.try_encode(addr)
    }

    #[inline(always)]
    pub unsafe fn dyn_trusted_serializer(&self) -> Ptr<TrustedSectionSerializer> {
        Ptr::new(((*self.p().cast::<Ptr<SerializerVtable>>()).trusted_serializer)(self.p().raw()))
    }

    #[inline]
    pub unsafe fn trusted_serializer_mut(&self) -> Ptr<TrustedSectionSerializer> { Ptr::null() }

    #[inline]
    pub unsafe fn trusted_serializer(&self) -> Ptr<TrustedSectionSerializer> { self.dyn_trusted_serializer() }

    #[inline]
    pub unsafe fn queue_deferred_object(&self, obj: TaggedHeapObject) {
        rt::dcheck!(self.reference_map.lookup_reference(obj).is_null());
        self.deferred_objects.push_heap_object(obj);
    }

    #[inline]
    pub unsafe fn reference_map(&self) -> Ptr<SerializerReferenceMap> { self.reference_map.p() }

    #[inline]
    pub unsafe fn root_index_map(&self) -> Ptr<RootIndexMap> { self.root_index_map.p() }

    #[inline]
    pub unsafe fn allow_unknown_external_references_for_testing(&self) -> bool {
        bitand_4(self.flags, Snapshot::ALLOW_UNKNOWN_EXTERNAL_REFERENCES_FOR_TESTING).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn allow_active_isolate_for_testing(&self) -> bool {
        bitand_4(self.flags, Snapshot::ALLOW_ACTIVE_ISOLATE_FOR_TESTING).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn reconstruct_read_only_and_shared_object_caches_for_testing(&self) -> bool {
        bitand_4(self.flags, Snapshot::RECONSTRUCT_READ_ONLY_AND_SHARED_OBJECT_CACHES_FOR_TESTING).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn allow_serializing_all_trusted_objects(&self) -> bool {
        bitand_4(self.flags, Snapshot::ALLOW_SERIALIZING_ALL_TRUSTED_OBJECTS).to_mask_type() != 0
    }

    #[inline]
    pub unsafe fn serializer_tracks_serialization_statistics(&self) -> bool {
        self.serializer_tracks_serialization_statistics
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
    pub serialize_read_only_pointers_as_raw_data: unsafe fn(*const Serializer) -> bool,
    pub trusted_serializer: unsafe fn(*mut Serializer) -> *mut TrustedSectionSerializer,
    pub serialize_trusted_external_reference: unsafe fn(*mut Serializer, u32, ExternalPointerTag) -> bool,
}

pub static SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SerializerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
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
        serialize_object_impl: |p0, p1, p2| rt::pure_virtual(),
        must_be_deferred: |p0, p1| unsafe { (*p0).must_be_deferred(rt::same_bytes(p1)) },
        serialize_sliced_strings_as_sequential_strings: |p0| unsafe {
            (*p0).serialize_sliced_strings_as_sequential_strings()
        },
        serialize_read_only_pointers_as_raw_data: |p0| unsafe { (*p0).serialize_read_only_pointers_as_raw_data() },
        trusted_serializer: |p0| unsafe {
            let p_ = (*p0).trusted_serializer_mut();
            p_.raw()
        },
        serialize_trusted_external_reference: |p0, p1, p2| unsafe {
            (*p0).serialize_trusted_external_reference(rt::same_bytes(p1), p2)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializerObjectSerializer {
    pub base: ObjectVisitor,
    pub isolate: Ptr<Isolate>,
    pub serializer: Ptr<Serializer>,
    pub object: Handle_2<HeapObject>,
    pub sink: Ptr<SnapshotByteSink>,
    pub bytes_processed_so_far: i32,
}

rt::derives!(SerializerObjectSerializer, base: ObjectVisitor);

impl SerializerObjectSerializer {
    #[inline]
    pub unsafe fn new(serializer: Ptr<Serializer>, obj: Handle_2<HeapObject>, sink: Ptr<SnapshotByteSink>) -> Self {
        let mut this = Self {
            base: ObjectVisitor::new(),
            isolate: serializer.isolate(),
            serializer,
            object: obj,
            sink,
            bytes_processed_so_far: 0,
        };
        this.vptr = Ptr::new(rt::table!(SERIALIZER_OBJECT_SERIALIZER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitor::destroy(self); }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }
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
    unsafe fn destroy(this: *mut SerializerObjectSerializer) { SerializerObjectSerializer::destroy(&*this) }
}

pub static SERIALIZER_OBJECT_SERIALIZER_VTABLE: rt::Const<(rt::VTable<SerializerObjectSerializerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SerializerObjectSerializerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_maybe_object_slot(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe { (*p0).visit_code_target(rt::same_bytes(p1), Ptr::new(p2)) },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                (*p0).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                (*p0).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                (*p0).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                (*p0).visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_map_pointer(rt::same_bytes(p1))
            },
        },
    },));

impl Serializer {
    // Include the non-inl header before the rest of the headers.

    /// Compares obj with not_mapped_symbol root. When V8_EXTERNAL_CODE_SPACE is
    /// enabled it compares full pointers.
    #[inline(always)]
    pub unsafe fn is_not_mapped_symbol(&self, obj: TaggedHeapObject) -> bool {
        let not_mapped_symbol = TaggedObject::from_tagged_impl(
            ReadOnlyRoots::from_isolate(self.isolate()).not_mapped_symbol().base.base.base,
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
        obj.base.ptr() == not_mapped_symbol.ptr()
    }

    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, flags: Flags<u32, u32, u32>) {
        *self.p().cast::<SerializerDeserializer>().m() = SerializerDeserializer::new();
        self.m().vptr = Ptr::new(rt::table!(SERIALIZER_VTABLE));
        self.m().sink = SnapshotByteSink::new();
        self.m().isolate = isolate;
        self.m().reference_map = SerializerReferenceMap::new(isolate);
        self.external_reference_encoder.construct(isolate);
        self.root_index_map.construct(isolate);
        self.m().code_address_map = unique_ptr::<CodeAddressMap, default_delete<CodeAddressMap>>::new();
        self.m().code_buffer = vector::<u8, allocator<u8>>::new();
        self.m().deferred_objects = GlobalHandleVector::<HeapObject>::new(isolate.heap_mut());
        self.m().num_back_refs = 0;
        self.m().backref_locations = vector::<BackrefLocation, allocator<BackrefLocation>>::new();
        self.m().backref_counts = vector::<u32, allocator<u32>>::new();
        self.m().dispatch_handle_map = UnorderedMapU32JSDispatchHandle::new();
        self.m().next_forward_ref_id = 0;
        self.m().unresolved_forward_refs = 0;
        self.m().forward_refs_per_pending_object =
            IdentityMapDefaultAllocationPolicy::new(isolate.heap_mut(), rt::zeroed!(DefaultAllocationPolicy));
        self.m().seen_backing_stores_index = 1;
        self.m().recursion_depth = 0;
        self.m().flags = flags;
        self.m().serializer_tracks_serialization_statistics = true;
        self.m().allocation_size = [0; NUMBER_OF_SNAPSHOT_SPACES as usize];
    }

    pub unsafe fn count_allocation(&self, map: Tagged<Map>, size: i32, space: SnapshotSpace) {
        // DCHECK(v8_flags.serialization_statistics);
        let space_number = space as i32;
        let p = self.allocation_size.p().cast::<usize>().offset(space_number as isize);
        *p.m() = (*p).wrapping_add(size as usize);
    }

    pub unsafe fn total_allocation_size(&self) -> i32 {
        let mut sum: i32 = 0;
        for space in 0..NUMBER_OF_SNAPSHOT_SPACES {
            sum = sum.wrapping_add(*self.allocation_size.p().cast::<usize>().offset(space as isize) as i32);
        }
        sum
    }
}

pub unsafe fn to_string(space: SnapshotSpace) -> Ptr<i8> {
    match space {
        SnapshotSpace::ReadOnlyHeap => c"ReadOnlyHeap".p(),
        SnapshotSpace::Old => c"Old".p(),
        SnapshotSpace::Code => c"Code".p(),
        SnapshotSpace::Trusted => c"Trusted".p(),
    }
}

impl Serializer {
    pub unsafe fn output_statistics(&self, name: Ptr<i8>) {
        if !V8_FLAGS.serialization_statistics.to_value() {
            return;
        }
        printf(c"%s:\n".p(), rt::va!(name));
        if !self.serializer_tracks_serialization_statistics() {
            printf(c"  <serialization statistics are not tracked>\n".p(), rt::va!());
            return;
        }
        printf(c"  Spaces (bytes):\n".p(), rt::va!());
        for space in rt::values_in(ALL_SNAPSHOT_SPACES.p()) {
            printf(c"%16s".p(), rt::va!(to_string(space)));
        }
        printf(c"\n".p(), rt::va!());
        for space in rt::values_in(ALL_SNAPSHOT_SPACES.p()) {
            printf(c"%16zu".p(), rt::va!(*self.allocation_size.p().cast::<usize>().offset(space as isize)));
        }
        printf(c"\n".p(), rt::va!());
    }
}

pub static ALL_SNAPSHOT_SPACES: rt::Const<[SnapshotSpace; 3]> =
    rt::Const::new([SnapshotSpace::ReadOnlyHeap, SnapshotSpace::Old, SnapshotSpace::Code]);

impl Serializer {
    pub unsafe fn serialize_deferred_objects(&self) {
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c"Serializing deferred objects\n".p(), rt::va!());
        }
        let while_with_handle_isolate = self.isolate();
        let mut should_exit = !!self.deferred_objects.empty();
        let mut while_with_handle_it: i32 = 0;
        while !should_exit && {
            should_exit = true;
            true
        } {
            {
                let _loop_scope = rt::scoped(HandleScope::new(while_with_handle_isolate));
                while !self.deferred_objects.empty()
                    && (while_with_handle_it < 1024 || {
                        should_exit = false;
                        false
                    })
                {
                    'next: {
                        let obj = handle::<_, Handle_2<HeapObject>>(self.deferred_objects.pop(), self.isolate());
                        let back_reference =
                            self.reference_map().lookup_reference_direct_handle(DirectHandle::from_handle(obj));
                        if !back_reference.is_null() {
                            if V8_FLAGS.trace_serializer.to_value() {
                                printf(c" Deferred heap object ".p(), rt::va!());
                                short_print(obj.deref_heap_object().base, *stdout.p());
                                printf(c" was already serialized\n".p(), rt::va!());
                            }
                            break 'next;
                        }
                        if V8_FLAGS.trace_serializer.to_value() {
                            printf(c" Encoding deferred heap object\n".p(), rt::va!());
                        }
                        self.dyn_serialize_deferred_object(obj);
                    }
                    while_with_handle_it = while_with_handle_it.wrapping_add(1);
                }
            }
            while_with_handle_it = 0;
        }
        self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"Finished with deferred objects".p());
    }

    pub unsafe fn serialize_deferred_object(&self, obj: Handle_2<HeapObject>) {
        rt::scoped!(
            SerializerObjectSerializer,
            obj_serializer = SerializerObjectSerializer::new(self.p(), obj, self.sink.p())
        );
        obj_serializer.serialize(SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn serialize_object(&self, mut obj: Handle_2<HeapObject>, slot_type: SerializerDeserializerSlotType) {
        if is_inaccessible(obj.deref_heap_object()) {
            // Only some roots are inaccessible.
            self.serialize_root(obj.deref_heap_object());
            // DCHECK(result);
            return;
        }
        if is_thin_string_heap_object(obj.deref_heap_object()) {
            // ThinStrings are just an indirection to an internalized string, so elide
            // the indirection and serialize the actual string directly.
            obj = Handle_2::<HeapObject>::from_handle(handle::<_, Handle_2<InternalizedString>>(
                cast::<ThinString, HeapObject, _, Tagged<ThinString>>(obj.deref_heap_object()).actual(),
                self.isolate(),
            ));
        } else if is::<HeapObject, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(
            obj.deref_heap_object(),
        ) {
            let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj.deref_heap_object());
            // The only expected Code objects here are baseline code and builtins.
            if matches!(code.kind(), CodeKind::BASELINE) {
                // For now just serialize the BytecodeArray instead of baseline code.
                // TODO(v8:11429,pthier): Handle Baseline code in cases we want to
                // serialize it.
                sbxcheck!(outside_sandbox(code.base.address()), c"OutsideSandbox(code.address())");
                obj = Handle_2::<HeapObject>::from_handle_bytecode_array(handle(
                    code.bytecode_or_interpreter_data(),
                    self.isolate(),
                ));
            } else {
                check!(code.is_builtin(), c"code->is_builtin()");
            }
        }
        self.serialize_object_impl(obj, slot_type);
    }

    pub unsafe fn must_be_deferred(&self, object: TaggedHeapObject) -> bool { false }

    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let current = start;
        while current.lt(end.base) {
            self.serialize_root_object(current);
            current.inc::<{ SLOT_DATA_SIZE_USIZE }>();
        }
    }

    pub unsafe fn serialize_root_object(&self, slot: FullObjectSlot) {
        let o = slot.deref();
        if is_smi_object(o) {
            self.put_smi_root(slot);
        } else {
            self.serialize_object(Handle_2::with_location(slot.location()), SerializerDeserializerSlotType::AnySlot);
        }
    }

    /// Returns true if the object was successfully serialized as a root.
    pub unsafe fn serialize_root(&self, obj: TaggedHeapObject) -> bool {
        let mut root_index = RootIndex::UndefinedValue;
        // Derived serializers are responsible for determining if the root has
        // actually been serialized before calling this.
        if self.root_index_map().lookup(obj, root_index.p()) {
            self.put_root(root_index);
            return true;
        }
        false
    }

    /// Returns true if the object was successfully serialized as back reference.
    pub unsafe fn serialize_back_reference(&self, obj: TaggedHeapObject) -> bool {
        let reference = self.reference_map.lookup_reference(obj);
        if reference.is_null() {
            return false;
        }
        // Encode the location of an already deserialized object in order to write
        // its location into a later object.  We can encode the location as an
        // offset from the start of the deserialized objects or as an offset
        // backwards from the current allocation pointer.
        if reference.is_attached_reference() {
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Encoding attached reference %d\n".p(), rt::va!(reference.attached_reference_index()));
            }
            self.put_attached_reference(*reference);
        } else {
            // DCHECK(reference->is_back_reference());
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Encoding back reference to: ".p(), rt::va!());
                short_print(obj.base, *stdout.p());
                printf(c"\n".p(), rt::va!());
            }
            self.put_back_reference(obj, *reference);
        }
        true
    }

    /// Returns true if the object was successfully serialized as pending object.
    pub unsafe fn serialize_pending_object(&self, obj: TaggedHeapObject) -> bool {
        let refs_to_object = self.forward_refs_per_pending_object.find_tagged(TaggedObject::from_tagged_impl(obj.base));
        if refs_to_object.is_null() {
            return false;
        }
        self.put_pending_forward_reference(refs_to_object);
        true
    }

    /// Returns true if the given heap object is a bytecode handler code object.
    pub unsafe fn object_is_bytecode_handler(&self, obj: TaggedHeapObject) -> bool {
        if !is::<HeapObject, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(obj) {
            return false;
        }
        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj);
        matches!(code.kind(), CodeKind::BYTECODE_HANDLER)
    }

    pub unsafe fn put_root(&self, root: RootIndex) {
        let root_index = root as i32;
        let object = cast::<HeapObject, Object, _, TaggedHeapObject>(self.isolate().root(root));
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding root %d:".p(), rt::va!(root_index));
            short_print(object.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        rt::check!(!RootsTable::is_in_trusted_object_map_list(root) || (RootsTable::is_in_serializable_trusted_object_map_list(root) || self.allow_serializing_all_trusted_objects()), v8_fatal, c"RootsTable::IsInTrustedObjectMapList(root) implies RootsTable::IsInSerializableTrustedObjectMapList(root) || allow_serializing_all_trusted_objects()");
        // Assert that the first 32 root array items are a conscious choice. They are
        // chosen so that the most common ones can be encoded more efficiently.
        const { assert!(RootIndex::ArgumentsMarker as i32 == SerializerDeserializer::ROOT_ARRAY_CONSTANTS_COUNT) };
        // TODO(ulan): Check that it works with young large objects.
        if root_index < SerializerDeserializer::ROOT_ARRAY_CONSTANTS_COUNT
            && !HeapLayout::in_young_generation_heap_object(object)
        {
            self.sink.put(
                BytecodeValueEncoder::<{ SerializerDeserializer::ROOT_ARRAY_CONSTANTS }, 0, 31, RootIndex>::encode(
                    root,
                ),
                c"RootConstant".p(),
            );
        } else {
            self.sink.put(SerializerDeserializer::ROOT_ARRAY, c"RootSerialization".p());
            self.sink.put_uint30(root_index as u32, c"root_index".p());
        }
    }

    pub unsafe fn put_smi_root(&self, slot: FullObjectSlot) {
        // Serializing a smi root in compressed pointer builds will serialize the
        // full object slot (of SYSTEM_POINTER_SIZE) to avoid complications during
        // deserialization (endianness or smi sequences).
        const { assert!(SLOT_DATA_SIZE_USIZE == size_of::<usize>()) };
        const { assert!(SLOT_DATA_SIZE_USIZE == SYSTEM_POINTER_SIZE as usize) };
        self.sink.put(
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(SIZE_IN_TAGGED),
            c"Smi".p(),
        );
        let mut raw_value = cast::<Smi, Object, _, TaggedSmi>(slot.deref()).ptr();
        let raw_value_as_bytes = raw_value.p().cast::<u8>();
        self.sink.put_raw(raw_value_as_bytes, BYTES_TO_OUTPUT as usize, c"Bytes".p());
    }
}

pub const BYTES_TO_OUTPUT: i32 = SLOT_DATA_SIZE_USIZE as i32;

pub const SIZE_IN_TAGGED: i32 = SLOT_DATA_SIZE_USIZE as i32 >> TAGGED_SIZE_LOG2;

impl Serializer {
    pub unsafe fn put_back_reference(&self, object: TaggedHeapObject, reference: SerializerReference) {
        let index = reference.back_ref_index();
        // DCHECK_EQ(object, *back_refs[index]);
        let pos = self.sink.position();
        self.sink.put(SerializerDeserializer::BACKREF, c"Backref".p());
        self.sink.put_uint30(index, c"BackRefIndex".p());
        let len = checked_cast_u8_usize(self.sink.position().wrapping_sub(pos));
        self.backref_locations.push_back_move(BackrefLocation { position: pos, index, length: len });
        if index as usize >= self.backref_counts.size() {
            self.backref_counts.resize_with_value(self.num_back_refs as usize, Ptr::to(&mut 0));
        }
        let p = self.backref_counts.index_mut(index as usize);
        *p.m() = (*p).wrapping_add(1);
    }

    pub unsafe fn put_attached_reference(&self, reference: SerializerReference) {
        rt::dcheck!(reference.is_attached_reference());
        self.sink.put(SerializerDeserializer::ATTACHED_REFERENCE, c"AttachedRef".p());
        self.sink.put_uint30(reference.attached_reference_index(), c"AttachedRefIndex".p());
    }

    pub unsafe fn put_repeat_root(&self, repeat_count: i32, root_index: RootIndex) {
        if repeat_count <= SerializerDeserializer::LAST_ENCODABLE_FIXED_REPEAT_ROOT_COUNT {
            self.sink.put(
                <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_REPEAT_ROOT }, 2, 17>>::encode::<2>(repeat_count),
                c"FixedRepeatRoot".p(),
            );
        } else {
            self.sink.put(SerializerDeserializer::VARIABLE_REPEAT_ROOT, c"VariableRepeatRoot".p());
            self.sink.put_uint30(VariableRepeatRootCount::encode(repeat_count) as u32, c"repeat count".p());
        }
        rt::dcheck!(root_index as u32 <= 255);
        self.sink.put(root_index as u8, c"root index".p());
    }

    /// Emit a marker noting that this slot is a forward reference to the an
    /// object which has not yet been serialized.
    pub unsafe fn put_pending_forward_reference(&self, refs: Ptr<Ptr<vector<i32, allocator<i32>>>>) {
        self.sink.put(SerializerDeserializer::REGISTER_PENDING_FORWARD_REF, c"RegisterPendingForwardRef".p());
        self.m().unresolved_forward_refs = self.unresolved_forward_refs.wrapping_add(1);
        // Register the current slot with the pending object.
        let forward_ref_id = self.next_forward_ref_id;
        self.m().next_forward_ref_id = forward_ref_id.wrapping_add(1);
        if (*refs).is_null() {
            // The IdentityMap holding the pending object reference vectors does not
            // support non-trivial types; in particular it doesn't support destructors
            // on values. So, we manually allocate a vector with new, and delete it when
            // resolving the pending object.
            *refs.m() = rt::new_at(
                rt::operator_new(size_of::<vector<i32, allocator<i32>>>()).cast::<vector<i32, allocator<i32>>>(),
                vector::<i32, allocator<i32>>::new(),
            );
        }
        (*refs).push_back_copy(forward_ref_id);
    }

    /// Resolve the given previously registered forward reference to the current
    /// object.
    pub unsafe fn resolve_pending_forward_reference(&self, forward_reference_id: i32) {
        self.sink.put(SerializerDeserializer::RESOLVE_PENDING_FORWARD_REF, c"ResolvePendingForwardRef".p());
        self.sink.put_uint30(forward_reference_id as u32, c"with this index".p());
        self.m().unresolved_forward_refs = self.unresolved_forward_refs.wrapping_sub(1);
        // If there are no more unresolved forward refs, reset the forward ref id to
        // zero so that future forward refs compress better.
        if self.unresolved_forward_refs == 0 {
            self.m().next_forward_ref_id = 0;
        }
    }

    pub unsafe fn encode_external_reference(&self, addr: usize) -> ExternalReferenceEncoderValue {
        let result = self.external_reference_encoder.try_encode(addr);
        if result.is_nothing() {
            let addr_ptr = Ptr::new(addr as *mut rt::c_void);
            OS::print_error(c"Unknown external reference %p.\n".p(), rt::va!(addr_ptr));
            OS::print_error(c"%s\n".p(), rt::va!(ExternalReferenceTable::resolve_symbol(addr_ptr)));
            OS::abort();
        }
        result.from_just()
    }

    #[inline(always)]
    pub unsafe fn dyn_serialize_trusted_external_reference(
        &self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        ((*self.p().cast::<Ptr<SerializerVtable>>()).serialize_trusted_external_reference)(
            self.p().raw(),
            rt::same_bytes(reference),
            tag,
        )
    }

    /// Returns true if the sandboxed external reference was serialized as a
    /// reference into the trusted section.
    /// The untrusted section must not contain external pointers or their tags, so
    /// it refers to them by index into a table in the trusted section.
    pub unsafe fn serialize_trusted_external_reference(
        &self,
        reference: ExternalReferenceEncoderValue,
        tag: ExternalPointerTag,
    ) -> bool {
        let trusted = self.dyn_trusted_serializer();
        if !true || trusted.is_null() {
            return false;
        }
        self.sink.put(SerializerDeserializer::TRUSTED_EXTERNAL_REF, c"TrustedExternalRef".p());
        self.sink.put_uint30(trusted.add_external_reference(reference, tag), c"TrustedExternalRefIndex".p());
        true
    }

    /// Returns true if the resource of an external string was serialized as a
    /// reference into the trusted section, see kExternalStringResource.
    pub unsafe fn serialize_trusted_external_string_resource(&self, reference: ExternalReferenceEncoderValue) -> bool {
        let trusted = self.dyn_trusted_serializer();
        if !true || trusted.is_null() {
            return false;
        }
        self.sink.put(SerializerDeserializer::TRUSTED_EXTERNAL_REF, c"TrustedExternalRef".p());
        self.sink.put_uint30(
            trusted.add_cpp_heap_pointer(reference, EXTERNAL_STRING_RESOURCE_TAG),
            c"TrustedExternalRefIndex".p(),
        );
        true
    }

    /// Returns true if |obj| was serialized as a reference to an export of the
    /// trusted section.
    /// The untrusted section can only reach exposed trusted objects, and exports
    /// all of them. Which trusted objects a code cache may contain is decided by
    /// SERIALIZABLE_TRUSTED_OBJECT_MAP_ROOT_LIST (see Serializer::put_root).
    pub unsafe fn serialize_trusted_export(&self, obj: TaggedHeapObject) -> bool {
        let trusted = self.dyn_trusted_serializer();
        if !true || trusted.is_null() || !is_exposed_trusted_object(obj) {
            return false;
        }
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding trusted export reference to: ".p(), rt::va!());
            short_print(obj.base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        self.sink.put(SerializerDeserializer::TRUSTED_EXPORT_REF, c"TrustedExportRef".p());
        self.sink.put_uint30(trusted.export(obj), c"TrustedExportIndex".p());
        true
    }

    /// Register that the given object shouldn't be immediately serialized, but
    /// will be serialized later and any references to it should be pending forward
    /// references.
    pub unsafe fn register_object_is_pending(&self, obj: TaggedHeapObject) {
        if self.is_not_mapped_symbol(obj) {
            return;
        }
        // Add the given object to the pending objects -> forward refs map.
        self.forward_refs_per_pending_object.find_or_insert_tagged(TaggedObject::from_tagged_impl(obj.base));
        // If the above emplace didn't actually add the object, then the object must
        // already have been registered pending by deferring. It might not be in the
        // deferred objects queue though, since it may be the very object we just
        // popped off that queue, so just check that it can be deferred.
        // DCHECK_IMPLIES(find_result.already_exists, *find_result.entry != nullptr);
        // DCHECK_IMPLIES(find_result.already_exists, can_be_deferred(obj, SlotType::AnySlot));
    }

    /// Resolve the given pending object reference with the current object.
    pub unsafe fn resolve_pending_object(&self, obj: TaggedHeapObject) {
        if self.is_not_mapped_symbol(obj) {
            return;
        }
        let mut refs = Ptr::<vector<i32, allocator<i32>>>::null();
        check!(
            self.forward_refs_per_pending_object.delete_tagged(TaggedObject::from_tagged_impl(obj.base), refs.p()),
            c"forward_refs_per_pending_object_.Delete(obj, &refs)"
        );
        if !refs.is_null() {
            for index in rt::values(refs.begin_mut().__i, refs.end_mut().__i) {
                self.resolve_pending_forward_reference(index);
            }
            // See put_pending_forward_reference -- we have to manually manage the memory
            // of non-trivial IdentityMap values.
            if !refs.is_null() {
                refs.destroy();
                rt::operator_delete(refs.cast::<rt::c_void>());
            }
        }
    }

    pub unsafe fn optimize_back_references(&self) {
        rt::scoped!(vector<u32, allocator<u32>>, candidates = vector::<u32, allocator<u32>>::new());
        let mut i: u32 = 0;
        while (i as usize) < self.backref_counts.size() {
            if *self.backref_counts.index_mut(i as usize) >= 2 {
                candidates.push_back_copy(i);
            }
            i = i.wrapping_add(1);
        }
        if candidates.empty() {
            self.backref_locations.clear();
            self.backref_counts.clear();
            return;
        }
        if candidates.size() > SerializerDeserializer::FIXED_BACKREF_COUNT as usize {
            partial_sort(
                candidates.begin_mut(),
                candidates.begin_mut().add(SerializerDeserializer::FIXED_BACKREF_COUNT as isize),
                candidates.end_mut(),
                move |a: u32, b: u32| -> bool {
                    if *self.backref_counts.index_mut(a as usize) != *self.backref_counts.index_mut(b as usize) {
                        return *self.backref_counts.index_mut(a as usize) > *self.backref_counts.index_mut(b as usize);
                    }
                    a > b
                },
            );
            candidates.resize(SerializerDeserializer::FIXED_BACKREF_COUNT as usize);
        }
        // -1: not selected; -2: selected, awaiting 1st occurrence; >= 0: fixed slot.
        rt::scoped!(vector<i16, allocator<i16>>, fixed_slot = vector::<i16, allocator<i16>>::with_n_and_value_2(self.backref_counts.size(), Ptr::to(&mut -1)));
        for index in rt::values(candidates.begin_mut().__i, candidates.end_mut().__i) {
            *fixed_slot.index_mut(index as usize).m() = -2;
        }
        let data = self.sink.mutable_data();
        let mut read_pos: usize = 0;
        let mut write_pos: usize = 0;
        let mut next_slot: i16 = 0;
        for loc in rt::each(self.backref_locations.begin_mut().__i, self.backref_locations.end_mut().__i) {
            let slot = *fixed_slot.index_mut(loc.index as usize);
            if slot == -1 {
                continue;
            }
            if slot == -2 {
                rt::dcheck!(*data.add(loc.position) == SerializerDeserializer::BACKREF);
                *data.add(loc.position).m() = SerializerDeserializer::REGISTER_FIXED_BACKREF;
                *fixed_slot.index_mut(loc.index as usize).m() = next_slot;
                next_slot = next_slot.wrapping_add(1);
                continue;
            }
            let span = loc.position.wrapping_sub(read_pos);
            if write_pos != read_pos && span > 0 {
                rt::memmove(data.add(write_pos).cast::<rt::c_void>(), data.add(read_pos).cast::<rt::c_void>(), span);
            }
            write_pos = write_pos.wrapping_add(span);
            let v = write_pos;
            write_pos = v.wrapping_add(1);
            *data.add(v).m() =
                <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_BACKREF }, 0, 127>>::encode_fixed_backref(
                    slot as i32,
                );
            read_pos = loc.position.wrapping_add(loc.length as usize);
        }
        if write_pos != read_pos {
            let tail = self.sink.position().wrapping_sub(read_pos);
            if tail > 0 {
                rt::memmove(data.add(write_pos).cast::<rt::c_void>(), data.add(read_pos).cast::<rt::c_void>(), tail);
            }
            write_pos = write_pos.wrapping_add(tail);
            self.sink.resize(write_pos);
        }
        self.backref_locations.clear();
        self.backref_counts.clear();
    }

    /// get_int reads 4 bytes at once, requiring padding at the end.
    /// Use padding_offset to specify the space you want to use after padding.
    pub unsafe fn pad(&self, padding_offset: i32) {
        // DCHECK(backref_locations.empty());
        // The non-branching get_int will read up to 3 bytes too far, so we need
        // to pad the snapshot to make sure we don't read over the end.
        for _ in 0..(size_of::<i32>() - 1) as u32 {
            self.sink.put(SerializerDeserializer::NOP, c"Padding".p());
        }
        // Pad up to pointer size for checksum.
        while !is_aligned_usize_isize(self.sink.position().wrapping_add(padding_offset as usize), POINTER_ALIGNMENT) {
            self.sink.put(SerializerDeserializer::NOP, c"Padding".p());
        }
    }

    pub unsafe fn finish_untrusted_section(&self) {
        self.sink.put(SerializerDeserializer::SYNCHRONIZE, c"EndOfUntrustedSection".p());
        self.optimize_back_references();
        self.pad(0);
    }

    /// We may not need the code address map for logging for every instance
    /// of the serializer.  Initialize it on demand.
    pub unsafe fn initialize_code_address_map(&self) {
        self.isolate.initialize_logging_and_counters();
        self.code_address_map
            .assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_code_address_map(self.isolate)).0));
    }

    pub unsafe fn copy_code(&self, istream: Tagged<InstructionStream>) -> Tagged<InstructionStream> {
        self.code_buffer.clear(); // Clear buffer without deleting backing store.
        // Add InstructionStream padding which is usually added by the allocator.
        // While this doesn't guarantee the exact same alignment, it's enough to
        // fulfill the alignment requirements of writes during relocation.
        self.code_buffer.resize(InstructionStream::CODE_ALIGNMENT_MINUS_CODE_HEADER as usize);
        let size = istream.size();
        self.code_buffer.insert_copy_with_last_str(
            __wrap_iter::from_ptr(self.code_buffer.end_mut()),
            Ptr::new(istream.base.address() as *mut u8),
            Ptr::new(istream.base.address().wrapping_add(size as usize) as *mut u8),
        );
        // When pointer compression is enabled the checked cast will try to
        // decompress map field of off-heap InstructionStream object.
        unchecked_cast_heap_object(HeapObject::from_address(
            self.code_buffer.index_mut(InstructionStream::CODE_ALIGNMENT_MINUS_CODE_HEADER as usize).raw() as usize,
        ))
    }
}

impl SerializerObjectSerializer {
    pub unsafe fn serialize_prologue(&self, space: SnapshotSpace, size: i32, map: Tagged<Map>) {
        if self.serializer.code_address_map.to_bool() {
            let code_name = self.serializer.code_address_map.lookup(self.object.address());
            if V8_FLAGS.log.to_value() {
                self.serializer.isolate.v8_file_logger().code_name_event(
                    self.object.address(),
                    self.sink.position() as i32,
                    code_name,
                );
            }
        }
        let _cmp = size > TAGGED_SIZE;
        rt::check!(_cmp, v8_fatal, c"size > kTaggedSize");
        sbxcheck!(is_aligned_i32_i32(size, TAGGED_SIZE), c"IsAligned(size, kTaggedSize)");
        if is_meta_map_heap_object(self.object.deref_heap_object()) {
            if map.base.base.eq(ReadOnlyRoots::from_isolate(self.isolate()).meta_map().base.base.base) {
                rt::dcheck!(matches!(space, SnapshotSpace::ReadOnlyHeap));
                self.sink.put(SerializerDeserializer::NEW_CONTEXTLESS_META_MAP, c"NewContextlessMetaMap".p());
                self.sink.put_uint30(map.instance_type() as u32, c"MetaMapInstanceType".p());
            } else {
                rt::dcheck!(matches!(space, SnapshotSpace::Old));
                // DCHECK(IsContext(map->native_context_or_null()));
                self.sink.put(SerializerDeserializer::NEW_CONTEXTFUL_META_MAP, c"NewContextfulMetaMap".p());
                self.sink.put_uint30(map.instance_type() as u32, c"MetaMapInstanceType".p());
                // Defer serialization of the native context in order to break
                // a potential cycle through the map slot:
                //   MAP -> meta map -> NativeContext -> ... -> MAP
                // Otherwise it'll be a "forward ref to a map" problem: deserializer
                // will not be able to create {obj} because {MAP} is not deserialized yet.
                let native_context = map.native_context();
                // Sanity check - the native context must not be serialized yet since
                // it has a contextful map and thus the respective meta map must be
                // serialized first. So we don't have to search the native context
                // among the back refs before adding it to the deferred queue.
                rt::dcheck!(self.serializer.reference_map().lookup_reference(native_context.base).is_null());
                if self
                    .serializer
                    .forward_refs_per_pending_object
                    .find_tagged(TaggedObject::from_tagged_impl(native_context.base.base))
                    .is_null()
                {
                    self.serializer.register_object_is_pending(native_context.base);
                    self.serializer.queue_deferred_object(native_context.base);
                }
            }
            rt::dcheck!(size == Map::SIZE);
        } else {
            self.sink.put(
                BytecodeValueEncoder::<{ SerializerDeserializer::NEW_OBJECT }, 0, 3, SnapshotSpace>::encode(space),
                c"NewObject".p(),
            );
            // Until the space for the object is allocated, it is considered "pending".
            self.serializer.register_object_is_pending(self.object.deref_heap_object());
            // Serialize map (first word of the object) before anything else, so that
            // the deserializer can access it when allocating. Make sure that the map
            // is known to be being serialized for the map slot, so that it is not
            // deferred.
            rt::dcheck!(is_map_heap_object(map.base));
            self.serializer.serialize_object(
                Handle_2::from_handle(handle::<_, Handle_2<Map>>(map, self.isolate())),
                SerializerDeserializerSlotType::MapSlot,
            );
            // The deserializer reads the size of fixed-size objects from their map.
            if map.instance_size_in_words() == VARIABLE_SIZE_SENTINEL {
                self.sink.put_uint30((size >> OBJECT_ALIGNMENT_BITS) as u32, c"ObjectSizeInWords".p());
            }
            if is_extended_map_heap_object(self.object.deref_heap_object()) {
                // Extended maps store their actual size in bit_field_ex, write it
                // upfront to make sure the ExtendedMap size can be fully initialized,
                // before deserializing tagged fields which might cause GC.
                // It must be serialized right after the map field.
                self.sink.put(SerializerDeserializer::EXTENDED_MAP_BIT_FIELD_EX, c"NewExtendedMap".p());
                self.sink.put(
                    cast::<ExtendedMap, HeapObject, _, Tagged<ExtendedMap>>(self.object.deref_heap_object())
                        .bit_field_ex()
                        .to_value(),
                    c"ExtendedMap::bit_field_ex".p(),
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
            if is_exposed_trusted_object(self.object.deref_heap_object()) {
                let _cmp = matches!(space, SnapshotSpace::Trusted);
                rt::check!(_cmp, v8_fatal, c"space == SnapshotSpace::kTrusted");
                self.sink
                    .put(SerializerDeserializer::INITIALIZE_SELF_TRUSTED_POINTER, c"InitializeSelfTrustedPointer".p());
            }
            // Now that the object is allocated, we can resolve pending references to
            // it.
            self.serializer.resolve_pending_object(self.object.deref_heap_object());
        }
        if V8_FLAGS.serialization_statistics.to_value() {
            self.serializer.count_allocation(self.object.map(), size, space);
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
        self.serializer.m().num_back_refs = self.serializer.num_back_refs.wrapping_add(1);
        if !self.serializer.is_not_mapped_symbol(self.object.deref_heap_object()) {
            // Only add the object to the map if it's not not_mapped_symbol, else
            // the reference IdentityMap has issues. We don't expect to have back
            // references to the not_mapped_symbol anyway, so it's fine.
            let back_reference =
                SerializerReference::back_reference(self.serializer.num_back_refs.wrapping_sub(1) as u32);
            (*self.serializer.reference_map()).add(self.object.deref_heap_object(), back_reference);
            // DCHECK_EQ(*object, *serializer->back_refs[back_reference.back_ref_index()]);
            // DCHECK_EQ(back_reference.back_ref_index(), serializer->reference_map() ->lookup_reference(object)
            //     ->back_ref_index());
        }
    }

    pub unsafe fn serialize_backing_store(
        &self,
        backing_store: Ptr<rt::c_void>,
        byte_length: u32,
        max_byte_length: Maybe<u32>,
    ) -> u32 {
        let reference_ptr = self.serializer.reference_map().lookup_backing_store(backing_store);
        // Serialize the off-heap backing store.
        if !reference_ptr.is_null() {
            return reference_ptr.off_heap_backing_store_index();
        }
        if max_byte_length.is_just() {
            self.sink
                .put(SerializerDeserializer::OFF_HEAP_RESIZABLE_BACKING_STORE, c"Off-heap resizable backing store".p());
        } else {
            self.sink.put(SerializerDeserializer::OFF_HEAP_BACKING_STORE, c"Off-heap backing store".p());
        }
        self.sink.put_uint32(byte_length, c"length".p());
        if max_byte_length.is_just() {
            self.sink.put_uint32(max_byte_length.from_just(), c"max length".p());
        }
        self.sink.put_raw(backing_store.cast(), byte_length as usize, c"BackingStore".p());
        rt::dcheck!(0 != self.serializer.seen_backing_stores_index);
        let v = self.serializer.seen_backing_stores_index;
        self.serializer.m().seen_backing_stores_index = v.wrapping_add(1);
        let reference = SerializerReference::off_heap_backing_store_reference(v);
        // Mark this backing store as already serialized.
        self.serializer.reference_map().add_backing_store(backing_store, reference);
        reference.off_heap_backing_store_index()
    }

    pub unsafe fn serialize_js_typed_array(&self) {
        let mut ref_ = SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL;
        let typed_array = cast::<JSTypedArray, HeapObject, _, Tagged<JSTypedArray>>(self.object.deref_heap_object());
        if !typed_array.is_on_heap() && !typed_array.is_detached_or_out_of_bounds() {
            // Explicitly serialize the backing store now.
            let buffer = cast::<JSArrayBuffer, JSArrayBuffer, _, Tagged<JSArrayBuffer>>(typed_array.buffer());
            // We cannot store byte_length or max_byte_length larger than uint32
            // range in the snapshot.
            let byte_length_size = buffer.get_byte_length();
            check_le!(
                byte_length_size,
                u32::MAX as usize,
                c"byte_length_size <= size_t{std::numeric_limits<uint32_t>::max()}"
            );
            let byte_length = byte_length_size as u32;
            let mut max_byte_length = nothing::<u32>();
            if *buffer.is_resizable_by_js().to_ref() {
                check_le_2!(
                    buffer.max_byte_length(),
                    u32::MAX,
                    c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()"
                );
                max_byte_length = just(buffer.max_byte_length() as u32);
            }
            let byte_offset = typed_array.byte_offset();
            // We need to calculate the backing store from the data pointer
            // because the ArrayBuffer may already have been serialized.
            let backing_store =
                Ptr::new((typed_array.data_ptr().raw() as usize).wrapping_sub(byte_offset) as *mut rt::c_void);
            ref_ = self.serialize_backing_store(backing_store, byte_length, max_byte_length);
        }
        self.serialize_object();
        self.sink.put_uint30(ref_, c"BackingStoreRef".p());
    }

    pub unsafe fn serialize_js_array_buffer(&self) {
        let mut ref_ = SerializerDeserializer::EMPTY_BACKING_STORE_REF_SENTINEL;
        let buffer = cast::<JSArrayBuffer, HeapObject, _, Tagged<JSArrayBuffer>>(self.object.deref_heap_object());
        // We cannot store byte_length or max_byte_length larger than uint32 range
        // in the snapshot.
        let byte_length_size = buffer.get_byte_length();
        check_le_2!(byte_length_size, u32::MAX, c"byte_length_size <= std::numeric_limits<uint32_t>::max()");
        let byte_length = byte_length_size as u32;
        let mut max_byte_length = nothing::<u32>();
        if *buffer.is_resizable_by_js().to_ref() {
            check_le_2!(
                buffer.max_byte_length(),
                u32::MAX,
                c"buffer->max_byte_length() <= std::numeric_limits<uint32_t>::max()"
            );
            max_byte_length = just(buffer.max_byte_length() as u32);
        }
        // Only serialize non-empty backing stores.
        if !buffer.is_empty() {
            ref_ = self.serialize_backing_store(buffer.backing_store(), byte_length, max_byte_length);
        }
        self.serialize_object();
        self.sink.put_uint30(ref_, c"BackingStoreRef".p());
    }

    pub unsafe fn serialize_native_context(&self) {
        let context = cast::<Context, HeapObject, _, Tagged<Context>>(self.object.deref_heap_object());
        let saved_next_context_link = context.next_context_link();
        context.set_next_context_link(
            TaggedObject::from_tagged_impl(
                ReadOnlyRoots::from_isolate(self.isolate()).undefined_value().base.base.base,
            ),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        self.serialize_object();
        context.set_next_context_link(saved_next_context_link, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn serialize_external_string(&self) {
        // For external strings with known resources, their resource slots are
        // serialized via visit_cpp_heap_pointer. For the rest we serialize them to
        // look like ordinary sequential strings.
        let string = cast::<ExternalString, HeapObject, _, Handle_2<ExternalString>>(self.object);
        let resource = string.resource(self.isolate()).raw() as usize;
        check_4!(resource, c"resource");
        let mut reference = ExternalReferenceEncoderValue::new();
        if self.serializer.external_reference_encoder.try_encode(resource).to(reference.p()) {
            rt::dcheck!(reference.is_from_api());
            self.serialize_object();
        } else {
            self.serialize_external_string_as_sequential_string();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize_external_string_as_sequential_string(&self) {
        // Instead of serializing this as an external string, we serialize
        // an imaginary sequential string with the same content.
        rt::dcheck!(is_external_string_heap_object(self.object.deref_heap_object()));
        let string =
            <DirectHandle<ExternalString>>::from_handle(
                cast::<ExternalString, HeapObject, _, Handle_2<ExternalString>>(self.object),
            );
        let length = string.length();
        let one_byte = is_external_one_byte_string_heap_object(self.object.deref_heap_object());
        let content: Ptr<u8> = if one_byte {
            let ext_resource =
                cast::<ExternalOneByteString, ExternalString, _, DirectHandle<ExternalOneByteString>>(string)
                    .resource();
            let _cmp = length as usize == ext_resource.length();
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ext_resource.data().cast()
        } else {
            let ext_resource =
                cast::<ExternalTwoByteString, ExternalString, _, DirectHandle<ExternalTwoByteString>>(string)
                    .resource();
            let _cmp = length as usize == ext_resource.length();
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ext_resource.data().cast()
        };
        self.serialize_string_as_sequential_string(one_byte, length, content);
    }

    pub unsafe fn serialize_sliced_string_as_sequential_string(&self) {
        // Instead of serializing this as a sliced string, we serialize an imaginary
        // sequential string with the same content, so that it does not depend on its
        // parent.
        rt::dcheck!(is_sliced_string_heap_object(self.object.deref_heap_object()));
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = cast::<String, HeapObject, _, Tagged<String>>(self.object.deref_heap_object()).get_flat_content(no_gc.p()));
        rt::dcheck!(flat.is_flat());
        let length = flat.length();
        if flat.is_one_byte() {
            self.serialize_string_as_sequential_string(true, length, flat.to_one_byte_vector().begin());
            return;
        }
        let chars = flat.to_uc16_vector();
        if String::is_one_byte(chars.begin(), length) {
            // The parent of the slice is two-byte, but its contents are one-byte, so
            // serialize a one-byte string (which is also what copying them would
            // create).
            rt::object!(mut one_byte = UniqueArray::<u8>::new_for_overwrite(length as usize));
            copy_chars_u16_u8(one_byte.begin().raw(), chars.begin().raw(), length as usize);
            self.serialize_string_as_sequential_string(true, length, one_byte.begin());
            return;
        }
        self.serialize_string_as_sequential_string(false, length, chars.begin().cast());
    }

    pub unsafe fn serialize_string_as_sequential_string(&self, one_byte: bool, length: u32, content: Ptr<u8>) {
        let roots = ReadOnlyRoots::from_isolate(self.isolate());
        let string = <DirectHandle<String>>::from_handle(cast::<String, HeapObject, _, Handle_2<String>>(self.object));
        let map = <Tagged<Map>>::new();
        // Find the map and size for the imaginary sequential string.
        let internalized = is_internalized_string_heap_object(self.object.deref_heap_object());
        let content_size: i32;
        let allocation_size: i32;
        if one_byte {
            map.assign::<ReadOnly<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(if internalized {
                roots.internalized_one_byte_string_map()
            } else {
                roots.seq_one_byte_string_map()
            });
            allocation_size = SeqOneByteString::size_for(length as i32);
            content_size = (length as i32).wrapping_mul(CHAR_SIZE);
        } else {
            map.assign::<ReadOnly<Map>, TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>>(if internalized {
                roots.internalized_two_byte_string_map()
            } else {
                roots.seq_two_byte_string_map()
            });
            allocation_size = SeqTwoByteString::size_for(length as i32);
            content_size = (length as i32).wrapping_mul(SHORT_SIZE);
        }
        let space = SnapshotSpace::Old;
        self.serialize_prologue(space, allocation_size, map);
        // Output the rest of the imaginary string.
        let bytes_to_output = allocation_size.wrapping_sub(size_of::<HeapObject>() as i32);
        rt::dcheck!(is_aligned_i32_i32(bytes_to_output, TAGGED_SIZE));
        let slots_to_output = bytes_to_output >> TAGGED_SIZE_LOG2;
        // Output raw data header. Do not bother with common raw length cases here.
        self.sink.put(SerializerDeserializer::VARIABLE_RAW_DATA, c"RawDataForString".p());
        self.sink.put_uint30(slots_to_output as u32, c"length".p());
        // Serialize string header (except for map).
        const { assert!(offset_of!(SeqString, base.base.raw_hash_field) == size_of::<HeapObject>()) };
        const {
            assert!(
                offset_of!(SeqString, base.length)
                    == offset_of!(SeqString, base.base.raw_hash_field) + size_of::<u32>()
            )
        };
        const { assert!(size_of::<SeqString>() == size_of::<HeapObject>() + size_of::<u32>() + size_of::<u32>()) };
        self.sink.put_uint32(string.raw_hash_field(), c"StringHash".p());
        self.sink.put_uint32(length, c"StringLength".p());
        // Serialize string content.
        self.sink.put_raw(content, content_size as usize, c"StringContent".p());
        // Since the allocation size is rounded up to object alignment, there
        // maybe left-over bytes that need to be padded.
        let padding_size =
            (allocation_size as usize).wrapping_sub(size_of::<SeqString>()).wrapping_sub(content_size as usize);
        rt::dcheck!(0 <= padding_size && padding_size < OBJECT_ALIGNMENT as usize);
        for _ in 0..padding_size {
            self.sink.put(0, c"StringPadding".p());
        }
    }

    pub unsafe fn serialize(&self, slot_type: SerializerDeserializerSlotType) {
        rt::scoped!(RecursionScope, recursion = RecursionScope::new(self.serializer));
        let raw = self.object.deref_heap_object();
        // Defer objects as "pending" if they cannot be serialized now, or if we
        // exceed a certain recursion depth. Some objects cannot be deferred.
        let should_defer = recursion.exceeds_maximum() || self.serializer.must_be_deferred(raw);
        if should_defer && SerializerDeserializer::can_be_deferred(raw, slot_type) {
            if V8_FLAGS.trace_serializer.to_value() {
                printf(c" Deferring heap object: ".p(), rt::va!());
                short_print(self.object.deref_heap_object().base, *stdout.p());
                printf(c"\n".p(), rt::va!());
            }
            // Deferred objects are considered "pending".
            self.serializer.register_object_is_pending(raw);
            self.serializer.put_pending_forward_reference(
                self.serializer.forward_refs_per_pending_object.find_tagged(TaggedObject::from_tagged_impl(raw.base)),
            );
            self.serializer.queue_deferred_object(raw);
            return;
        } else if V8_FLAGS.trace_serializer.to_value() && recursion.exceeds_maximum() {
            printf(c" Exceeding max recursion depth by %d for: ".p(), rt::va!(recursion.exceeds_maximum_by()));
            short_print(self.object.deref_heap_object().base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        if V8_FLAGS.trace_serializer.to_value() {
            printf(c" Encoding heap object: ".p(), rt::va!());
            short_print(self.object.deref_heap_object().base, *stdout.p());
            printf(c"\n".p(), rt::va!());
        }
        let instance_type = self.object.map().instance_type();
        if is_external_string(instance_type) {
            self.serialize_external_string();
            return;
        }
        if is_sliced_string(instance_type) && self.serializer.dyn_serialize_sliced_strings_as_sequential_strings() {
            self.serialize_sliced_string_as_sequential_string();
            return;
        }
        if is_js_typed_array(instance_type) {
            self.serialize_js_typed_array();
            return;
        }
        if is_js_array_buffer(instance_type) {
            self.serialize_js_array_buffer();
            return;
        }
        if is_native_context(instance_type) {
            self.serialize_native_context();
            return;
        }
        if is_script(instance_type) {
            // Clear cached line ends & compiled lazy function positions.
            cast::<Script, HeapObject, _, Handle_2<Script>>(self.object)
                .set_line_ends(TaggedUnion::from_tagged_smi(Smi::zero()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            cast::<Script, HeapObject, _, Handle_2<Script>>(self.object).set_compiled_lazy_function_positions(
                TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(self.isolate()).undefined_value()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
        }
        rt::dcheck!(!is_free_space_or_filler(self.object.deref_heap_object()));
        self.serialize_object();
    }
}

pub unsafe fn get_snapshot_space(isolate: Ptr<Isolate>, object: TaggedHeapObject) -> SnapshotSpace {
    if ReadOnlyHeap::contains_heap_object(object) {
        SnapshotSpace::ReadOnlyHeap
    } else {
        let heap_space = MutablePage::from_heap_object(isolate, object).owner_identity();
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
    pub unsafe fn serialize_object(&self) {
        let map = self.object.map();
        let size = self.object.size_from_map(map);
        let space = get_snapshot_space(self.isolate(), self.object.deref_heap_object());
        self.serialize_prologue(space, size, map);
        // Serialize the rest of the object.
        check_eq!(0, self.bytes_processed_so_far, c"0 == bytes_processed_so_far_");
        self.m().bytes_processed_so_far = TAGGED_SIZE;
        self.serialize_content(map, size);
    }

    /// This function outputs or skips the raw data between the last pointer and
    /// up to the current position.
    pub unsafe fn serialize_content(&self, map: Tagged<Map>, size: i32) {
        let raw = self.object.deref_heap_object();
        // Iterate references first.
        visit_object_body_map(self.isolate(), map, raw, self.p().cast());
        // Then output data payload, if any.
        self.output_raw_data(raw.address().wrapping_add(size as usize));
    }

    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers_compressed_maybe_object_slot(
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }
}

/// Whether the slot's value is the same in each process, so that it can be
/// written as it is.
pub unsafe fn is_raw_data(
    slot: CompressedMaybeObjectSlot,
    end: CompressedMaybeObjectSlot,
    cage_base: PtrComprCageBase,
    raw_read_only_pointers: bool,
) -> bool {
    let value = slot.load_with_cage_base(cage_base);
    if value.is_smi() {
        return true;
    }
    if !raw_read_only_pointers {
        return false;
    }
    // With static roots, read-only objects have fixed addresses in the cage. The
    // read-only snapshot has its own pointers as they are, too.
    let mut object = TaggedHeapObject::new();
    if !value.get_heap_object_with_result_weak(object.p()) || !HeapLayout::in_read_only_space(object) {
        return false;
    }
    // The least number of equal roots in a row that are written as a repeated
    // root.
    let min_repeated_roots: i32 = 8;
    if end.sub(slot.base) < min_repeated_roots as usize {
        return true;
    }
    for i in 1..min_repeated_roots {
        if slot.add(i as u32).load_with_cage_base(cage_base).ne(value.base) {
            return true;
        }
    }
    false
}

impl SerializerObjectSerializer {
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let cage_base = PtrComprCageBase::from_isolate(self.isolate());
        let raw_read_only_pointers = self.serializer.dyn_serialize_read_only_pointers_as_raw_data();
        let mut current = start;
        while current.lt(end.base) {
            while current.lt(end.base) && is_raw_data(current, end, cage_base, raw_read_only_pointers) {
                current.inc::<{ SLOT_DATA_SIZE_U32 }>();
            }
            if current.lt(end.base) {
                self.output_raw_data(current.address());
            }
            // TODO(ishell): Revisit this change once we stick to 32-bit compressed
            // tagged values.
            while current.lt(end.base) && current.load_with_cage_base(cage_base).is_cleared_weak() {
                self.sink.put(SerializerDeserializer::CLEARED_WEAK_REFERENCE, c"ClearedWeakReference".p());
                self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                current.inc::<{ SLOT_DATA_SIZE_U32 }>();
            }
            let mut current_contents = TaggedHeapObject::new();
            let mut reference_type = HeapObjectReferenceType::WEAK;
            while current.lt(end.base)
                && !is_raw_data(current, end, cage_base, raw_read_only_pointers)
                && current
                    .load_with_cage_base(cage_base)
                    .get_heap_object_with_result_and_reference_type(current_contents.p(), reference_type.p())
            {
                // Write a weak prefix if we need it. This has to be done before the
                // potential pending object serialization.
                if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                    self.sink.put(SerializerDeserializer::WEAK_PREFIX, c"WeakReference".p());
                }
                let obj = handle::<_, Handle_2<HeapObject>>(current_contents, self.isolate());
                if self.serializer.serialize_pending_object(obj.deref_heap_object()) {
                    self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                    current.inc::<{ SLOT_DATA_SIZE_U32 }>();
                    continue;
                }
                let mut root_index = RootIndex::UndefinedValue;
                // Compute repeat count and write repeat prefix if applicable.
                // Repeats are not subject to the write barrier so we can only use
                // immortal immovable root members. In practice we're most likely to only
                // repeat smaller root indices, so we limit the root index to 256 to keep
                // decoding simple.
                const { assert!(255 <= RootIndex::LAST_IMMORTAL_IMMOVABLE_ROOT as i32) };
                let repeat_end = current.add(1);
                if repeat_end.lt(end.base)
                    && self.serializer.root_index_map().lookup(obj.deref_heap_object(), root_index.p())
                    && root_index as u32 <= 255
                    && current.load_with_cage_base(cage_base).eq(repeat_end.load_with_cage_base(cage_base).base)
                    && matches!(reference_type, HeapObjectReferenceType::STRONG)
                {
                    rt::dcheck!(!HeapLayout::in_young_generation_heap_object(obj.deref_heap_object()));
                    while repeat_end.lt(end.base)
                        && repeat_end.load_with_cage_base(cage_base).eq(current.load_with_cage_base(cage_base).base)
                    {
                        repeat_end.post_inc::<{ SLOT_DATA_SIZE_U32 }>(0);
                    }
                    let repeat_count = repeat_end.sub(current.base) as i32;
                    current = repeat_end;
                    self.m().bytes_processed_so_far =
                        self.bytes_processed_so_far.wrapping_add(repeat_count.wrapping_mul(TAGGED_SIZE));
                    self.serializer.put_repeat_root(repeat_count, root_index);
                } else {
                    self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
                    current.inc::<{ SLOT_DATA_SIZE_U32 }>();
                    self.serializer.serialize_object(obj, SerializerDeserializerSlotType::AnySlot);
                }
            }
        }
    }

    // DCHECK(!host->has_instruction_stream());
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    /// All of these visitor functions are unreachable since we don't serialize
    /// InstructionStream objects anymore.
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }

    pub unsafe fn visit_external_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }

    pub unsafe fn visit_internal_reference(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }

    pub unsafe fn visit_off_heap_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        unreachable!()
    }

    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) { unreachable!() }

    pub unsafe fn output_external_reference(
        &self,
        mut target: usize,
        target_size: i32,
        sandboxify: bool,
        tag: ExternalPointerTag,
    ) {
        rt::dcheck!(target_size as i128 <= size_of::<usize>() as i128); // Must fit in Address.
        // DCHECK_IMPLIES(sandboxify, COMPRESS_POINTERS_BOOL);
        rt::dcheck!(!sandboxify || (tag != EXTERNAL_POINTER_NULL_TAG || target == NULL_ADDRESS));
        let mut encoded_reference = ExternalReferenceEncoderValue::new();
        let encoded_successfully: bool = if self.serializer.allow_unknown_external_references_for_testing() {
            self.serializer.try_encode_external_reference(target).to(encoded_reference.p())
        } else {
            encoded_reference = self.serializer.encode_external_reference(target);
            true
        };
        if !encoded_successfully {
            // In this case the serialized snapshot will not be used in a different
            // Isolate and thus the target address will not change between
            // serialization and deserialization. We can serialize seen external
            // references verbatim.
            check!(
                self.serializer.allow_unknown_external_references_for_testing(),
                c"serializer_->allow_unknown_external_references_for_testing()"
            );
            check!(is_aligned_i32_i32(target_size, TAGGED_SIZE), c"IsAligned(target_size, kTaggedSize)");
            check_le!(
                target_size,
                SerializerDeserializer::FIXED_RAW_DATA_COUNT * TAGGED_SIZE,
                c"target_size <= kFixedRawDataCount * kTaggedSize"
            );
            if sandboxify {
                let _cmp = target_size == SYSTEM_POINTER_SIZE;
                rt::check!(_cmp, v8_fatal, c"target_size == kSystemPointerSize");
                self.sink.put(SerializerDeserializer::SANDBOXED_RAW_EXTERNAL_REFERENCE, c"SandboxedRawReference".p());
                self.sink.put_raw(target.p().cast(), target_size as usize, c"raw pointer".p());
            } else {
                // Encode as FixedRawData instead of RawExternalReference as the target
                // may be less than SYSTEM_POINTER_SIZE large.
                let size_in_tagged = target_size >> TAGGED_SIZE_LOG2;
                self.sink.put(
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        size_in_tagged,
                    ),
                    c"FixedRawData".p(),
                );
                self.sink.put_raw(target.p().cast(), target_size as usize, c"raw pointer".p());
            }
        } else if sandboxify && self.serializer.dyn_serialize_trusted_external_reference(encoded_reference, tag) {
            return;
        } else if encoded_reference.is_from_api() {
            if sandboxify {
                self.sink.put(SerializerDeserializer::SANDBOXED_API_REFERENCE, c"SandboxedApiRef".p());
            } else {
                self.sink.put(SerializerDeserializer::API_REFERENCE, c"ApiRef".p());
            }
            self.sink.put_uint30(encoded_reference.index(), c"reference index".p());
        } else {
            if sandboxify {
                self.sink.put(SerializerDeserializer::SANDBOXED_EXTERNAL_REFERENCE, c"SandboxedExternalRef".p());
            } else {
                self.sink.put(SerializerDeserializer::EXTERNAL_REFERENCE, c"ExternalRef".p());
            }
            self.sink.put_uint30(encoded_reference.index(), c"reference index".p());
        }
        if sandboxify {
            self.sink.put_uint30(tag as u32, c"external pointer tag".p());
        }
    }

    pub unsafe fn visit_cpp_heap_pointer(&self, host: TaggedHeapObject, slot: CppHeapPointerSlot) {
        // If necessary, output any raw data preceding this slot.
        self.output_raw_data(slot.address());
        if is_external_string_heap_object(self.object.deref_heap_object()) {
            // API-registered resource (other external strings are serialized as
            // sequential strings, see serialize_external_string()); emit its index.
            let resource =
                cast::<ExternalString, HeapObject, _, Tagged<ExternalString>>(self.object.deref_heap_object())
                    .resource(self.isolate())
                    .raw() as usize;
            check_4!(resource, c"resource");
            let reference = self.serializer.encode_external_reference(resource);
            rt::dcheck!(reference.is_from_api());
            // Untrusted sections refer to it through the trusted section instead, like
            // for external pointers.
            if !self.serializer.serialize_trusted_external_string_resource(reference) {
                self.sink.put(SerializerDeserializer::EXTERNAL_STRING_RESOURCE, c"ExternalStringResource".p());
                self.sink.put_uint30(reference.index(), c"external string resource index".p());
            }
            self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(CPP_HEAP_POINTER_SLOT_SIZE);
            return;
        }
        // Currently there's only very limited support for CppHeapPointerSlot
        // serialization.
        //
        // We serialize the slot as initialized-but-unused slot.  The actual API
        // wrapper serialization is implemented in
        // `ContextSerializer::serialize_api_wrapper_fields()`.
        rt::dcheck!(
            is_js_api_wrapper_object_map(self.object.arrow_heap_object().arrow().map())
                || is_native_context_heap_object(self.object.deref_heap_object())
                || is_cpp_gc_managed_base_heap_object(self.object.deref_heap_object())
                || is_embedder_data_array(self.object.deref_heap_object())
        );
        const { assert!(CPP_HEAP_POINTER_SLOT_SIZE % TAGGED_SIZE == 0) };
        self.sink.put(
            <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                CPP_HEAP_POINTER_SLOT_SIZE >> TAGGED_SIZE_LOG2,
            ),
            c"FixedRawData".p(),
        );
        self.sink.put_raw(
            NULL_CPP_HEAP_POINTER_STATIC.p().cast(),
            CPP_HEAP_POINTER_SLOT_SIZE as usize,
            c"empty cpp heap pointer handle".p(),
        );
        self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(CPP_HEAP_POINTER_SLOT_SIZE);
    }

    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        let instance_type = self.object.map().instance_type();
        if is_foreign(instance_type)
            || is_js_external_object(instance_type)
            || is_accessor_info(instance_type)
            || is_interceptor_info(instance_type)
            || is_function_template_info(instance_type)
            || is_js_array_buffer(instance_type)
            || is_external_string(instance_type)
        {
            // If necessary, output any raw data preceding this slot.
            self.output_raw_data(slot.address());
            let handle = slot.relaxed_load_handle();
            let table = Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate()))
                .get_external_pointer_table_for(slot.tag_range());
            let value = table.get(handle, slot.tag_range());
            // We need to load the actual tag from the table here since the slot may
            // use a generic tag (e.g. kAnyExternalPointerTag) if the concrete tag is
            // unknown by the visitor (for example the case for Foreigns).
            let tag = table.get_tag(handle);
            if slot.tag_range().eq(CppHeapPointerTagRange::new(EXTERNAL_STRING_RESOURCE_DATA_TAG))
                || slot.tag_range().eq(CppHeapPointerTagRange::new(ARRAY_BUFFER_EXTENSION_TAG))
            {
                // resource_data is initialized in post_process_external_string, and
                // extension in post_process_new_js_receiver. Serializing them as null also
                // keeps the snapshot deterministic, as both hold values that are only
                // meaningful within the serializing isolate. They are written as raw
                // data, so that they need no external reference.
                const { assert!(EXTERNAL_POINTER_SLOT_SIZE % TAGGED_SIZE == 0) };
                self.sink.put(
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        EXTERNAL_POINTER_SLOT_SIZE >> TAGGED_SIZE_LOG2,
                    ),
                    c"FixedRawData".p(),
                );
                self.sink.put_raw(
                    NULL_EXTERNAL_POINTER_STATIC.p().cast(),
                    EXTERNAL_POINTER_SLOT_SIZE as usize,
                    c"null external pointer".p(),
                );
            } else {
                let sandboxify = true;
                self.output_external_reference(value, SYSTEM_POINTER_SIZE, sandboxify, tag);
            }
            self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(EXTERNAL_POINTER_SLOT_SIZE);
        } else {
            // Serialization of external references in other objects is handled
            // elsewhere or not supported.
            // See ContextSerializer::serialize_object_with_embedder_fields().
            // DCHECK(InstanceTypeChecker::is_js_object(instance_type) && Cast<JSObject>(host)->get_embedder_field_count() > 0);
        }
    }

    pub unsafe fn visit_trusted_pointer(
        &self,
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
        self.output_raw_data(slot.address());
        // The slot must be properly initialized at this point, so will always contain
        // a reference to a HeapObject.
        let slot_value = Handle_2::<HeapObject>::with_object_heap_object(
            cast::<HeapObject, Object, _, _>(slot.load(IsolateForSandbox::from_isolate(self.isolate()))),
            self.isolate(),
        );
        check!(is_heap_object_heap_object(slot_value.deref_heap_object()), c"IsHeapObject(*slot_value)");
        self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TRUSTED_POINTER_SIZE);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        check!(
            !self.serializer.serialize_pending_object(slot_value.deref_heap_object()),
            c"!serializer_->SerializePendingObject(*slot_value)"
        );
        self.sink.put(SerializerDeserializer::TRUSTED_POINTER_PREFIX, c"TrustedPointer".p());
        self.serializer.serialize_object(slot_value, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        // These fields only exist on the ExposedTrustedObject class, and they are
        // located directly after the Map word.
        // DCHECK_EQ(bytes_processed_so_far, offsetof(ExposedTrustedObject, self_trusted_pointer));
        // Nothing to do here. We already emitted the INITIALIZE_SELF_TRUSTED_POINTER
        // after processing the Map word in serialize_prologue.
        self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TRUSTED_POINTER_SIZE);
    }

    pub unsafe fn visit_protected_pointer(&self, host: Tagged<TrustedObject>, slot: ProtectedPointerSlot) {
        sbxcheck!(outside_sandbox(host.base.address()), c"OutsideSandbox(host.address())");
        let content = slot.base.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate()));
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if is_smi_object(content) {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        self.output_raw_data(slot.base.base.address());
        let object =
            Handle_2::<HeapObject>::with_object_heap_object(cast::<HeapObject, Object, _, _>(content), self.isolate());
        self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
        // Currently we cannot see pending objects here, but we may need to support
        // them in the future. They should already be supported by the deserializer.
        check!(
            !self.serializer.serialize_pending_object(object.deref_heap_object()),
            c"!serializer_->SerializePendingObject(*object)"
        );
        self.sink.put(SerializerDeserializer::PROTECTED_POINTER_PREFIX, c"ProtectedPointer".p());
        self.serializer.serialize_object(object, SerializerDeserializerSlotType::AnySlot);
    }

    pub unsafe fn visit_protected_pointer_protected_maybe_object_slot(
        &self,
        host: Tagged<TrustedObject>,
        slot: ProtectedMaybeObjectSlot,
    ) {
        sbxcheck!(outside_sandbox(host.base.address()), c"OutsideSandbox(host.address())");
        let maybe_content = slot.load();
        // Empty slots (Smi::zero()) and Smi slots can be skipped here.
        if maybe_content.is_smi() {
            return;
        }
        // If necessary, output any raw data preceding this slot.
        self.output_raw_data(slot.base.base.address());
        if maybe_content.is_cleared_weak() {
            self.sink.put(SerializerDeserializer::CLEARED_WEAK_REFERENCE, c"ClearedWeakReference".p());
            self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(TAGGED_SIZE);
            return;
        }
        let mut content = TaggedHeapObject::new();
        let mut reference_type = HeapObjectReferenceType::WEAK;
        if maybe_content.get_heap_object_with_result_and_reference_type(content.p(), reference_type.p()) {
            if matches!(reference_type, HeapObjectReferenceType::WEAK) {
                self.sink.put(SerializerDeserializer::WEAK_PREFIX, c"WeakReference".p());
            }
            let object = handle::<_, Handle_2<HeapObject>>(content, self.isolate());
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            check!(
                !self.serializer.serialize_pending_object(object.deref_heap_object()),
                c"!serializer_->SerializePendingObject(*object)"
            );
            self.sink.put(SerializerDeserializer::PROTECTED_POINTER_PREFIX, c"ProtectedPointer".p());
            self.serializer.serialize_object(object, SerializerDeserializerSlotType::AnySlot);
        }
    }

    pub unsafe fn visit_js_dispatch_table_entry(&self, host: TaggedHeapObject, handle: JSDispatchHandle) {
        let jdt = self.isolate().js_dispatch_table();
        // If the slot is empty, we will skip it here and then just serialize the
        // null handle as raw data.
        if eq_2(handle, NULL_JS_DISPATCH_HANDLE) {
            return;
        }
        // If necessary, output any raw data preceding this slot. The slot isn't
        // passed to this method, but each object has only one.
        rt::dcheck!(is_js_function_heap_object(host) || is_feedback_cell_heap_object(host));
        self.output_raw_data(host.address().wrapping_add(if is_js_function_heap_object(host) {
            offset_of!(JSFunction, dispatch_handle)
        } else {
            offset_of!(FeedbackCell, dispatch_handle)
        }));
        self.m().bytes_processed_so_far =
            self.bytes_processed_so_far.wrapping_add(round_up_value_i32(JS_DISPATCH_HANDLE_SIZE, TAGGED_SIZE as isize));
        let it = self.serializer.dispatch_handle_map.find_mut_js_dispatch_handle(handle.p());
        if eq(it, self.serializer.dispatch_handle_map.end_mut()) {
            let id = self.serializer.dispatch_handle_map.size() as u32;
            *self.serializer.dispatch_handle_map.index_copy_js_dispatch_handle(handle.p()).m() = id;
            self.sink.put(SerializerDeserializer::ALLOCATE_JS_DISPATCH_ENTRY, c"AllocateJSDispatchEntry".p());
            self.sink.put_uint30(jdt.get_parameter_count(handle) as u32, c"ParameterCount".p());
            // Currently we cannot see pending objects here, but we may need to support
            // them in the future. They should already be supported by the deserializer.
            let code = Handle_2::with_object(jdt.get_code(handle), self.isolate());
            sbxcheck!(code.is_builtin(), c"code->is_builtin()");
            check!(
                !self.serializer.serialize_pending_object(code.deref().base),
                c"!serializer_->SerializePendingObject(*code)"
            );
            self.serializer.serialize_object(Handle_2::from_handle(code), SerializerDeserializerSlotType::AnySlot);
        } else {
            self.sink.put(SerializerDeserializer::JS_DISPATCH_ENTRY, c"JSDispatchEntry".p());
            self.sink.put_uint30(it.second, c"EntryID".p());
        }
    }
}

/// Similar to output_raw_data, but substitutes the given field with the given
/// value instead of reading it from the object.
pub unsafe fn output_raw_with_custom_field(
    sink: Ptr<SnapshotByteSink>,
    object_start: usize,
    mut written_so_far: i32,
    mut bytes_to_write: i32,
    field_offset: i32,
    field_size: i32,
    field_value: Ptr<u8>,
) {
    let offset = field_offset.wrapping_sub(written_so_far);
    if 0 <= offset && offset < bytes_to_write {
        sbxcheck_ge!(bytes_to_write, offset.wrapping_add(field_size), c"bytes_to_write >= offset + field_size");
        sink.put_raw(
            Ptr::new(object_start.wrapping_add(written_so_far as usize) as *mut u8),
            offset as usize,
            c"Bytes".p(),
        );
        sink.put_raw(field_value, field_size as usize, c"Bytes".p());
        written_so_far = written_so_far.wrapping_add(offset.wrapping_add(field_size));
        bytes_to_write = bytes_to_write.wrapping_sub(offset.wrapping_add(field_size));
        sink.put_raw(
            Ptr::new(object_start.wrapping_add(written_so_far as usize) as *mut u8),
            bytes_to_write as usize,
            c"Bytes".p(),
        );
    } else {
        sink.put_raw(
            Ptr::new(object_start.wrapping_add(written_so_far as usize) as *mut u8),
            bytes_to_write as usize,
            c"Bytes".p(),
        );
    }
}

impl SerializerObjectSerializer {
    pub unsafe fn output_raw_data(&self, up_to: usize) {
        let object_start = self.object.address();
        let base = self.bytes_processed_so_far;
        let up_to_offset = up_to.wrapping_sub(object_start) as i32;
        let to_skip = up_to_offset.wrapping_sub(self.bytes_processed_so_far);
        let bytes_to_output = to_skip;
        sbxcheck!(is_aligned_i32_i32(bytes_to_output, TAGGED_SIZE), c"IsAligned(bytes_to_output, kTaggedSize)");
        let tagged_to_output = bytes_to_output / TAGGED_SIZE;
        self.m().bytes_processed_so_far = self.bytes_processed_so_far.wrapping_add(to_skip);
        {
            let _cmp = to_skip >= 0;
            rt::check!(_cmp, v8_fatal, c"to_skip >= 0");
        }
        if bytes_to_output != 0 {
            rt::dcheck!(to_skip == bytes_to_output);
            if tagged_to_output <= SerializerDeserializer::FIXED_RAW_DATA_COUNT {
                self.sink.put(
                    <BytecodeValueEncoder<{ SerializerDeserializer::FIXED_RAW_DATA }, 1, 32>>::encode::<1>(
                        tagged_to_output,
                    ),
                    c"FixedRawData".p(),
                );
            } else {
                self.sink.put(SerializerDeserializer::VARIABLE_RAW_DATA, c"VariableRawData".p());
                self.sink.put_uint30(tagged_to_output as u32, c"length".p());
            }
            if is_shared_function_info_heap_object(self.object.deref_heap_object()) {
                // The bytecode age field can be changed by GC concurrently.
                let mut field_value: u16 = 0;
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(SharedFunctionInfo, age) as i32,
                    size_of::<u16>() as i32,
                    field_value.p().cast(),
                );
            } else if is_code_heap_object(self.object.deref_heap_object()) {
                // The instruction_start field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    Code::INSTRUCTION_START_OFFSET as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    FIELD_VALUE.p().cast(),
                );
            } else if is_js_typed_array_heap_object(self.object.deref_heap_object()) {
                // The external_pointer field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSTypedArray, external_pointer) as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    OUTPUT_RAW_DATA_FIELD_VALUE.p().cast(),
                );
            } else if is_js_array_buffer_heap_object(self.object.deref_heap_object()) {
                // The backing_store field contains a raw value that will be
                // recomputed after deserialization, so write zeros to keep the snapshot
                // deterministic.
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    offset_of!(JSArrayBuffer, backing_store) as i32,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE.p().cast(),
                );
            } else if is_uncompiled_data_without_preparse_data_with_job(self.object.deref_heap_object()) {
                // The job field contains a raw pointer that is not valid after
                // deserialization, so write zeros instead.
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    20,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE.p().cast(),
                );
            } else if is_uncompiled_data_with_preparse_data_and_job(self.object.deref_heap_object()) {
                output_raw_with_custom_field(
                    self.sink,
                    object_start,
                    base,
                    bytes_to_output,
                    24,
                    size_of::<[u8; SYSTEM_POINTER_SIZE as usize]>() as i32,
                    SERIALIZER_OBJECT_SERIALIZER_OUTPUT_RAW_DATA_FIELD_VALUE_2.p().cast(),
                );
            } else if is_seq_string_heap_object(self.object.deref_heap_object()) {
                // SeqStrings may contain padding. Serialize the padding bytes as 0s to
                // make the snapshot content deterministic.
                let sizes = cast::<SeqString, HeapObject, _, Tagged<SeqString>>(self.object.deref_heap_object())
                    .get_data_and_padding_sizes();
                sbxcheck_eq!(
                    bytes_to_output,
                    sizes.data_size.wrapping_sub(base).wrapping_add(sizes.padding_size),
                    c"bytes_to_output == sizes.data_size - base + sizes.padding_size"
                );
                let data_bytes_to_output = sizes.data_size.wrapping_sub(base);
                sbxcheck_ge!(data_bytes_to_output, 0, c"data_bytes_to_output >= 0");
                sbxcheck_ge!(sizes.padding_size, 0, c"sizes.padding_size >= 0");
                self.sink.put_raw(
                    Ptr::new(object_start.wrapping_add(base as usize) as *mut u8),
                    data_bytes_to_output as usize,
                    c"SeqStringData".p(),
                );
                self.sink.put_n(sizes.padding_size as usize, 0, c"SeqStringPadding".p());
            } else {
                if is_scope_info_heap_object(self.object.deref_heap_object())
                    && cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>(self.object.deref_heap_object())
                        .has_inferred_function_name()
                {
                    let scope_info =
                        cast::<ScopeInfo, HeapObject, _, Tagged<ScopeInfo>>(self.object.deref_heap_object());
                    let inferred_name = TaggedObject::from_tagged_impl(scope_info.inferred_function_name().base.base);
                    if is_string(inferred_name)
                        && cast::<String, Object, _, Tagged<String>>(inferred_name).length() > 0
                        && up_to_offset >= scope_info.inferred_function_name_offset()
                    {
                        synchronization_point_test_only!(string_view::of(c"SerializerOutputRawDataScopeInfo"));
                    }
                }
                self.sink.put_raw(
                    Ptr::new(object_start.wrapping_add(base as usize) as *mut u8),
                    bytes_to_output as usize,
                    c"Bytes".p(),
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
    pub unsafe fn values(&self, isolate: Ptr<Isolate>) -> DirectHandle<FixedArray> {
        if self.size() == 0 {
            return DirectHandle::from_handle(isolate.factory().empty_fixed_array());
        }
        let externals = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            self.size() as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let raw = externals.deref();
        rt::scoped!(IteratableScope<i32, DefaultAllocationPolicy>, it_scope = <IteratableScope<i32, DefaultAllocationPolicy>>::new(self.map.p()));
        let it = it_scope.begin();
        while it.ne(it_scope.end()) {
            raw.set_value(*it.entry() as u32, it.key(), DEFAULT_MODE);
            it.inc();
        }
        externals
    }
}

impl Serializer {
    pub unsafe fn serialize_read_only_object_reference(
        &self,
        obj: TaggedHeapObject,
        sink: Ptr<SnapshotByteSink>,
    ) -> bool {
        if !HeapLayout::in_read_only_space(obj) {
            return false;
        }
        // For objects on the read-only heap, never serialize the object, but instead
        // create a back reference that encodes the page number as the chunk_index and
        // the aligned offset within the page.
        let address = obj.address();
        let chunk = BasePage::from_address_isolate(self.isolate(), address);
        let mut chunk_index: u32 = 0;
        let read_only_space = self.isolate().heap_mut().read_only_space();
        rt::dcheck!(!read_only_space.writable());
        let range = read_only_space.pages();
        for page in rt::values(range.begin().__i, range.end().__i) {
            if chunk == page.cast() {
                break;
            }
            chunk_index = chunk_index.wrapping_add(1);
        }
        let chunk_offset = (*chunk).offset(address) as u32;
        // DCHECK(is_aligned(chunk_offset, OBJECT_ALIGNMENT));
        rt::dcheck!(chunk_offset < REGULAR_PAGE_SIZE as u32);
        let encoded = (chunk_index << SerializerDeserializer::READ_ONLY_HEAP_REF_OFFSET_BITS)
            | (chunk_offset >> OBJECT_ALIGNMENT_BITS);
        sink.put(SerializerDeserializer::READ_ONLY_HEAP_REF, c"ReadOnlyHeapRef".p());
        sink.put_uint30(encoded, c"ReadOnlyHeapRef".p());
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/snapshot/serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
