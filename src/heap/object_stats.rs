// Copyright 2015 the V8 project authors. All rights reserved.
//
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/object-stats.cc, src/heap/object-stats.h

use crate::instance_types;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::core_::tunable::Call;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp};
use crate::lib::hash_table::{eq_hash_const_iterator, ne_hash_const_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::unordered_map::{UnorderedMapJSObjectFieldStats, eq};
use crate::lib::unordered_set::{UnorderedSetKeyEqualSafe, UnorderedSetUsize};
use crate::lib::utility::make_pair;
use crate::lib::vector::VectorObjectData;
use crate::opaque::{GCEpochTag, HeapObjectSizeTag};
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{check_lt_3, cmp_eq_impl_13, cmp_le_impl, v8_fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::{StrongAlias, print_gc_epoch};
use crate::src::base::vector::Vector;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{
    ACQUIRE_LOAD, DOUBLE_SIZE, EMBEDDER_DATA_SLOT_SIZE, HeapObjectReferenceType, SIZET_SIZE, SYSTEM_POINTER_SIZE,
    TAGGED_SIZE, TrustedPointerMode,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, TrustedCage, V8HeapCompressionSchemeImpl};
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::{Heap, HeapObjectsFiltering};
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::NonAtomicMarkingState;
use crate::src::heap::visit_object::visit_object;
use crate::src::objects::heap_object;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{cast, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind_is_optimized_js_function};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::dictionary::{
    GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryShape,
};
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::is_any;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, TaggedArrayBaseTrustedFixedArray, WeakArrayList};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::hash_table::{HashTable, HashTableBase};
use crate::src::objects::heap_object::{
    HeapObject, is_cell_heap_object, is_fixed_array_exact_heap_object, is_heap_number_heap_object,
    is_js_array_heap_object, is_js_collection, is_js_function_heap_object, is_js_global_object_heap_object,
    is_js_object_heap_object, is_native_context_heap_object, is_seq_string_heap_object, is_string, is_weak_array_list,
    is_weak_fixed_array, is_weak_fixed_array_heap_object,
};
use crate::src::objects::instance_type::{
    InstanceType, is_allocation_site, is_any_wasm_object_map, is_array_boilerplate_description, is_bytecode_array,
    is_context, is_descriptor_array, is_external_string, is_feedback_vector, is_fixed_array_exact,
    is_function_template_info, is_instruction_stream, is_js_global_object, is_js_object, is_map, is_script,
    is_shared_function_info, is_trusted_object,
};
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collection::JSCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject, JSReceiver};
use crate::src::objects::literal_objects::ArrayBoilerplateDescription;
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{Object, outside_sandbox_or_in_readonly_space};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{is_inaccessible, is_undefined, is_undefined_object};
use crate::src::objects::property_details::PropertyLocation;
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{ExternalPointerSlot, SLOT_DATA_SIZE_U32, TrustedPointerSlot};
use crate::src::objects::string::{ExternalString, SeqString, String};
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedUndefinedUnionFunctionTemplateInfo,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::Union;
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::{print_collection, print_i32};
use crate::src::utils::utils::print_f;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats {
    pub heap: *mut Heap,
    /// Object counts and used memory by InstanceType.
    pub object_counts: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_counts_last_time: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_sizes: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub object_sizes_last_time: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    /// Approximation of overallocated memory by InstanceType.
    pub over_allocated: [usize; ObjectStats::OBJECT_STATS_COUNT as usize],
    /// Detailed histograms by InstanceType.
    pub size_histogram: [[usize; ObjectStats::NUMBER_OF_BUCKETS as usize]; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub over_allocated_histogram:
        [[usize; ObjectStats::NUMBER_OF_BUCKETS as usize]; ObjectStats::OBJECT_STATS_COUNT as usize],
    pub tagged_fields_count: usize,
    pub embedder_fields_count: usize,
    pub inobject_smi_fields_count: usize,
    pub boxed_double_fields_count: usize,
    pub string_data_count: usize,
    pub raw_fields_count: usize,
    pub objects_main: VectorObjectData,
    pub objects_trusted: VectorObjectData,
    pub objects_code: VectorObjectData,
}

impl ObjectStats {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorObjectData::destroy(&raw mut (*this).objects_code);
        VectorObjectData::destroy(&raw mut (*this).objects_trusted);
        VectorObjectData::destroy(&raw mut (*this).objects_main);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ObjectStats {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ObjectStats::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsObjectData {
    pub address: u32,
    pub size: usize,
    pub type_: i32,
}

/// See description on VIRTUAL_INSTANCE_TYPE_LIST.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VirtualInstanceType {
    BYTECODE_HANDLER,
    FOR_TESTING,
    FOR_TESTING_JS,
    BUILTIN,
    REGEXP,
    WASM_FUNCTION,
    WASM_TO_CAPI_FUNCTION,
    WASM_TO_JS_FUNCTION,
    JS_TO_WASM_FUNCTION,
    C_WASM_ENTRY,
    INTERPRETED_FUNCTION,
    BASELINE,
    MAGLEV,
    TURBOFAN_JS,
    WASM_STACK_ENTRY,
    ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
    ARRAY_DICTIONARY_ELEMENTS_TYPE,
    ARRAY_ELEMENTS_TYPE,
    BOILERPLATE_ELEMENTS_TYPE,
    BOILERPLATE_PROPERTY_ARRAY_TYPE,
    BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
    BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
    BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
    COW_ARRAY_TYPE,
    DEOPTIMIZATION_DATA_TYPE,
    DEPENDENT_CODE_TYPE,
    DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
    EMBEDDED_OBJECT_TYPE,
    ENUM_KEYS_CACHE_TYPE,
    ENUM_INDICES_CACHE_TYPE,
    FEEDBACK_VECTOR_ENTRY_TYPE,
    FEEDBACK_VECTOR_HEADER_TYPE,
    FEEDBACK_VECTOR_SLOT_CALL_TYPE,
    FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE,
    FEEDBACK_VECTOR_SLOT_ENUM_TYPE,
    FEEDBACK_VECTOR_SLOT_LOAD_TYPE,
    FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE,
    FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
    FEEDBACK_VECTOR_SLOT_STORE_TYPE,
    FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE,
    FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
    GLOBAL_ELEMENTS_TYPE,
    GLOBAL_PROPERTIES_TYPE,
    JS_ARRAY_BOILERPLATE_TYPE,
    JS_COLLECTION_TABLE_TYPE,
    JS_OBJECT_BOILERPLATE_TYPE,
    JS_UNCOMPILED_FUNCTION_TYPE,
    MAP_ABANDONED_PROTOTYPE_TYPE,
    MAP_DEPRECATED_TYPE,
    MAP_DICTIONARY_TYPE,
    MAP_PROTOTYPE_DICTIONARY_TYPE,
    MAP_PROTOTYPE_TYPE,
    MAP_STABLE_TYPE,
    NUMBER_STRING_CACHE_TYPE,
    OBJECT_DICTIONARY_ELEMENTS_TYPE,
    OBJECT_ELEMENTS_TYPE,
    OBJECT_PROPERTY_ARRAY_TYPE,
    OBJECT_PROPERTY_DICTIONARY_TYPE,
    OBJECT_TO_CODE_TYPE,
    OPTIMIZED_CODE_LITERALS_TYPE,
    OTHER_CONTEXT_TYPE,
    PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
    PROTOTYPE_PROPERTY_ARRAY_TYPE,
    PROTOTYPE_PROPERTY_DICTIONARY_TYPE,
    PROTOTYPE_USERS_TYPE,
    REGEXP_MULTIPLE_CACHE_TYPE,
    RELOC_INFO_TYPE,
    RETAINED_MAPS_TYPE,
    SCRIPT_LIST_TYPE,
    SCRIPT_INFOS_TYPE,
    SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE,
    SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE,
    SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE,
    SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE,
    SERIALIZED_OBJECTS_TYPE,
    STRING_SPLIT_CACHE_TYPE,
    STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE,
    STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE,
    SOURCE_POSITION_TABLE_TYPE,
    UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
    WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
    WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
    WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE,
}

impl VirtualInstanceType {
    pub const LAST_VIRTUAL_TYPE: Self = Self::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE;
}

impl ObjectStats {
    pub const NO_OVER_ALLOCATION: usize = 0;

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        (*this).objects_main = VectorObjectData::new();
        (*this).objects_trusted = VectorObjectData::new();
        (*this).objects_code = VectorObjectData::new();
        Self::clear_object_stats(this, true);
    }

    /// ObjectStats are kept in two arrays, counts and sizes. Related stats are
    /// stored in a contiguous linear buffer. Stats groups are stored one after
    /// another.
    pub const FIRST_VIRTUAL_TYPE: i32 = instance_types::LAST_TYPE as i32 + 1;

    pub const OBJECT_STATS_COUNT: i32 = Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::LAST_VIRTUAL_TYPE as i32 + 1;

    #[inline]
    pub unsafe fn object_count_last_gc(this: *mut Self, index: usize) -> usize {
        *(&raw mut (*this).object_counts_last_time as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn object_size_last_gc(this: *mut Self, index: usize) -> usize {
        *(&raw mut (*this).object_sizes_last_time as *mut usize).add(index)
    }

    #[inline]
    pub unsafe fn heap(this: *mut Self) -> *mut Heap { (*this).heap }

    /// <32
    pub const FIRST_BUCKET_SHIFT: i32 = 5;

    /// >=1M
    pub const LAST_BUCKET_SHIFT: i32 = 20;

    pub const NUMBER_OF_BUCKETS: i32 = Self::LAST_BUCKET_SHIFT - Self::FIRST_BUCKET_SHIFT + 1;

    pub const LAST_VALUE_BUCKET_INDEX: i32 = Self::LAST_BUCKET_SHIFT - Self::FIRST_BUCKET_SHIFT;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsCollector {
    pub heap: *mut Heap,
    pub live: *mut ObjectStats,
    pub dead: *mut ObjectStats,
}

impl ObjectStatsCollector {
    #[inline]
    pub unsafe fn new(heap: *mut Heap, live: *mut ObjectStats, dead: *mut ObjectStats) -> Self {
        Self { heap, live, dead }
    }
}

pub static OBJECT_STATS_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStatsCollector {
    pub base: ObjectVisitorWithCageBases,
    pub field_stats_cache: UnorderedMapJSObjectFieldStats,
    pub heap: *mut Heap,
    pub tagged_fields_count: *mut usize,
    pub embedder_fields_count: *mut usize,
    pub inobject_smi_fields_count: *mut usize,
    pub boxed_double_fields_count: *mut usize,
    pub string_data_count: *mut usize,
    pub raw_fields_count: *mut usize,
}

impl FieldStatsCollector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const FIELD_STATS_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        UnorderedMapJSObjectFieldStats::destroy(&raw mut (*this).field_stats_cache);
        ObjectVisitorWithCageBases::destroy(this as *mut ObjectVisitorWithCageBases);
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct JSObjectFieldStats {
    pub bits: [u8; 3],
}

impl JSObjectFieldStats {
    #[inline(always)]
    pub unsafe fn embedded_fields_count(&self) -> u32 { rt::bits_get_wide((&raw const self.bits).cast(), 0, 10) as u32 }

    #[inline(always)]
    pub unsafe fn set_embedded_fields_count(&mut self, value: u32) {
        rt::bits_set_wide((&raw mut self.bits).cast(), 0, 10, value as u64)
    }

    #[inline(always)]
    pub unsafe fn smi_fields_count(&self) -> u32 { rt::bits_get_wide((&raw const self.bits).cast(), 10, 10) as u32 }

    #[inline(always)]
    pub unsafe fn set_smi_fields_count(&mut self, value: u32) {
        rt::bits_set_wide((&raw mut self.bits).cast(), 10, 10, value as u64)
    }
}

impl JSObjectFieldStats {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: [0; 3] } }
}

impl FieldStatsCollector {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        tagged_fields_count: *mut usize,
        embedder_fields_count: *mut usize,
        inobject_smi_fields_count: *mut usize,
        boxed_double_fields_count: *mut usize,
        string_data_count: *mut usize,
        raw_fields_count: *mut usize,
    ) -> Self {
        let mut this = Self {
            base: ObjectVisitorWithCageBases::from_heap(heap),
            field_stats_cache: UnorderedMapJSObjectFieldStats::new(),
            heap,
            tagged_fields_count,
            embedder_fields_count,
            inobject_smi_fields_count,
            boxed_double_fields_count,
            string_data_count,
            raw_fields_count,
        };
        this.base.base.vptr = &raw const FIELD_STATS_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn record_stats(this: *mut Self, host: TaggedHeapObject) {
        let old_pointer_fields_count = *(*this).tagged_fields_count;
        visit_object(Heap::isolate((*this).heap), host, this as *mut ObjectVisitor);
        let mut tagged_fields_count_in_object = (*(*this).tagged_fields_count).wrapping_sub(old_pointer_fields_count);
        let object_size_in_words = HeapObject::size(host.arrow()) / TAGGED_SIZE;
        let mut raw_fields_count_in_object =
            (object_size_in_words as usize).wrapping_sub(tagged_fields_count_in_object);
        if is_js_object_heap_object(host) {
            let field_stats = Self::get_inobject_field_stats(this, HeapObject::map(host.arrow()));
            // Embedder fields are already included into pointer words.
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.embedded_fields_count() as usize);
            *(*this).tagged_fields_count =
                (*(*this).tagged_fields_count).wrapping_sub(field_stats.embedded_fields_count() as usize);
            *(*this).embedder_fields_count =
                (*(*this).embedder_fields_count).wrapping_add(field_stats.embedded_fields_count() as usize);
            // Smi fields are also included into pointer words.
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.smi_fields_count() as usize);
            *(*this).tagged_fields_count =
                (*(*this).tagged_fields_count).wrapping_sub(field_stats.smi_fields_count() as usize);
            *(*this).inobject_smi_fields_count =
                (*(*this).inobject_smi_fields_count).wrapping_add(field_stats.smi_fields_count() as usize);
        } else if is_heap_number_heap_object(host) {
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub((DOUBLE_SIZE / TAGGED_SIZE) as usize);
            *(*this).boxed_double_fields_count = (*(*this).boxed_double_fields_count).wrapping_add(1);
        } else if is_seq_string_heap_object(host) {
            let string_data = (String::length_with_acquire_load_tag(
                cast::<TaggedHeapObject, Tagged<SeqString>, SeqString, HeapObject>(host).arrow() as *const String,
                ACQUIRE_LOAD,
            )
            .wrapping_mul(if String::is_one_byte_representation(
                cast::<TaggedHeapObject, Tagged<String>, String, HeapObject>(host).arrow(),
            ) {
                1i32
            } else {
                2i32
            } as u32)
                / TAGGED_SIZE as u32) as i32;
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub(string_data as usize);
            *(*this).string_data_count = (*(*this).string_data_count).wrapping_add(string_data as usize);
        }
        *(*this).raw_fields_count = (*(*this).raw_fields_count).wrapping_add(raw_fields_count_in_object);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        *(*this).tagged_fields_count =
            (*(*this).tagged_fields_count).wrapping_add(end.base.sub::<{ SLOT_DATA_SIZE_U32 }>(start.base));
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        *(*this).tagged_fields_count =
            (*(*this).tagged_fields_count).wrapping_add(end.base.sub::<{ SLOT_DATA_SIZE_U32 }>(start.base));
    }

    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(
        this: *mut Self,
        host: Tagged<Code>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        *(*this).tagged_fields_count = (*(*this).tagged_fields_count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_code_target(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        // InstructionStream target is most likely encoded as a relative 32-bit
        // offset and not as a full tagged value, so there's nothing to count.
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(this: *mut Self, host: Tagged<InstructionStream>, rinfo: *mut RelocInfo) {
        *(*this).tagged_fields_count = (*(*this).tagged_fields_count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        // Just do nothing, but avoid the inherited UNREACHABLE implementation.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStatsCollectorVtable {
    pub destroy: unsafe fn(*mut FieldStatsCollector),
    pub delete: unsafe fn(*mut FieldStatsCollector),
    pub visit_pointers: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut FieldStatsCollector, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut FieldStatsCollector, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut FieldStatsCollector, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut FieldStatsCollector, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut FieldStatsCollector, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut FieldStatsCollector, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut FieldStatsCollector, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut FieldStatsCollector, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut FieldStatsCollector, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut FieldStatsCollector, usize),
}

pub static FIELD_STATS_COLLECTOR_VTABLE: rt::Const<(rt::VTable<FieldStatsCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldStatsCollectorVtable {
            destroy: FieldStatsCollector::destroy,
            delete: |p0| unsafe {
                FieldStatsCollector::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                FieldStatsCollector::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                FieldStatsCollector::visit_pointers_compressed_maybe_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                FieldStatsCollector::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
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
                FieldStatsCollector::visit_code_target(p0, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                FieldStatsCollector::visit_embedded_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_trusted_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::trusted_pointer_mode(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe { FieldStatsCollector::visit_map_pointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl FieldStatsCollector {
    pub unsafe fn get_inobject_field_stats(this: *mut Self, map: Tagged<Map>) -> JSObjectFieldStats {
        let iter = UnorderedMapJSObjectFieldStats::find(&raw mut (*this).field_stats_cache, &raw const map);
        if !eq::<Tagged<Map>, JSObjectFieldStats>(
            iter,
            UnorderedMapJSObjectFieldStats::end(&raw mut (*this).field_stats_cache),
        ) {
            return (*iter.arrow()).second;
        }
        // Iterate descriptor array and calculate stats.
        let mut stats = JSObjectFieldStats::new();
        stats.set_embedded_fields_count(JSObject::get_embedder_field_count_with_map(map) as u32);
        if !Map::is_dictionary_map(map.arrow()) {
            let descriptors = Map::instance_descriptors(map.arrow());
            let mut range = Map::iterate_own_descriptors(map.arrow());
            let mut begin = InternalIndexRange::begin(&raw mut range);
            let end = InternalIndexRange::end(&raw mut range);
            while begin.ne(end) {
                let descriptor = InternalIndex::deref(&raw mut begin);
                let details = DescriptorArray::get_details(descriptors.arrow(), descriptor);
                if matches!(details.location(), PropertyLocation::Field) {
                    let index = FieldIndex::for_details(map, details);
                    // Stop on first out-of-object field.
                    if !index.is_inobject() {
                        break;
                    }
                    if details.representation().is_smi() {
                        stats.set_smi_fields_count(stats.smi_fields_count().wrapping_add(1));
                    }
                }
                InternalIndex::inc(&raw mut begin);
            }
        }
        UnorderedMapJSObjectFieldStats::insert_x(
            &raw mut (*this).field_stats_cache,
            &mut make_pair::<Tagged<Map>, JSObjectFieldStats>(map, stats),
        );
        stats
    }
}

impl ObjectStats {
    pub unsafe fn clear_object_stats(this: *mut Self, clear_last_time_stats: bool) {
        rt::memset_inline(
            &raw mut (*this).object_counts as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).object_sizes as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).over_allocated as *mut rt::c_void,
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).size_histogram as *mut rt::c_void,
            0i32,
            size_of::<[[usize; Self::NUMBER_OF_BUCKETS as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            &raw mut (*this).over_allocated_histogram as *mut rt::c_void,
            0i32,
            size_of::<[[usize; Self::NUMBER_OF_BUCKETS as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        if clear_last_time_stats {
            rt::memset_inline(
                &raw mut (*this).object_counts_last_time as *mut rt::c_void,
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
            rt::memset_inline(
                &raw mut (*this).object_sizes_last_time as *mut rt::c_void,
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
        }
        (*this).tagged_fields_count = 0;
        (*this).embedder_fields_count = 0;
        (*this).inobject_smi_fields_count = 0;
        (*this).boxed_double_fields_count = 0;
        (*this).string_data_count = 0;
        (*this).raw_fields_count = 0;
        VectorObjectData::clear(&raw mut (*this).objects_main);
        VectorObjectData::clear(&raw mut (*this).objects_trusted);
        VectorObjectData::clear(&raw mut (*this).objects_code);
    }
}

/// Tell the compiler to never inline this: occasionally, the optimizer will
/// decide to inline this and unroll the loop, making the compiled code more than
/// 100KB larger.
#[inline(never)]
pub unsafe fn print_json_array(array: *mut usize, len: i32) {
    print_f(c"[ ".as_ptr(), rt::va!());
    for i in 0..len {
        print_f(c"%zu".as_ptr(), rt::va!(*array.offset(i as isize)));
        if i != len - 1 {
            print_f(c", ".as_ptr(), rt::va!());
        }
    }
    print_f(c" ]".as_ptr(), rt::va!());
}

#[inline(never)]
pub unsafe fn dump_json_array(stream: *mut basic_stringstream, array: *mut usize, len: i32) {
    print_i32::<usize>(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        &print_collection::<Vector<usize>, *mut usize, Vector<usize>>(Vector::<usize>::with_data(array, len as usize)),
    );
}

impl ObjectStats {
    pub unsafe fn print_key_and_id(this: *mut Self, key: *const i8, mut gc_count: StrongAlias<GCEpochTag, u32>) {
        print_f(
            c"\"isolate\": \"%p\", \"id\": %d, \"key\": \"%s\", ".as_ptr(),
            rt::va!(
                Self::isolate(this) as *mut rt::c_void,
                *StrongAlias::<GCEpochTag, u32>::value(&raw mut gc_count),
                key
            ),
        );
    }

    /// The following functions are excluded from inline to reduce the overall
    /// binary size of VB. On x64 this save around 80KB.
    #[inline(never)]
    pub unsafe fn print_instance_type_json(
        this: *mut Self,
        key: *const i8,
        gc_count: StrongAlias<GCEpochTag, u32>,
        name: *const i8,
        index: i32,
    ) {
        print_f(c"{ ".as_ptr(), rt::va!());
        Self::print_key_and_id(this, key, gc_count);
        print_f(c"\"type\": \"instance_type_data\", ".as_ptr(), rt::va!());
        print_f(c"\"instance_type\": %d, ".as_ptr(), rt::va!(index));
        print_f(c"\"instance_type_name\": \"%s\", ".as_ptr(), rt::va!(name));
        print_f(
            c"\"overall\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).object_sizes as *mut usize).offset(index as isize)),
        );
        print_f(
            c"\"count\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).object_counts as *mut usize).offset(index as isize)),
        );
        print_f(
            c"\"over_allocated\": %zu, ".as_ptr(),
            rt::va!(*(&raw mut (*this).over_allocated as *mut usize).offset(index as isize)),
        );
        print_f(c"\"histogram\": ".as_ptr(), rt::va!());
        print_json_array(
            (&raw mut (*this).size_histogram as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::NUMBER_OF_BUCKETS,
        );
        print_f(c",".as_ptr(), rt::va!());
        print_f(c"\"over_allocated_histogram\": ".as_ptr(), rt::va!());
        print_json_array(
            (&raw mut (*this).over_allocated_histogram as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::NUMBER_OF_BUCKETS,
        );
        print_f(c" }\n".as_ptr(), rt::va!());
    }

    pub unsafe fn print_json(this: *mut Self, mut key: *const i8) {
        let time = Isolate::time_millis_since_init(Self::isolate(this));
        let mut gc_count = Heap::gc_count(Self::heap(this));
        // gc_descriptor
        print_f(c"{ ".as_ptr(), rt::va!());
        Self::print_key_and_id(this, key, gc_count);
        print_f(c"\"type\": \"gc_descriptor\", \"time\": %f }\n".as_ptr(), rt::va!(time));
        // field_data
        print_f(c"{ ".as_ptr(), rt::va!());
        Self::print_key_and_id(this, key, gc_count);
        print_f(c"\"type\": \"field_data\"".as_ptr(), rt::va!());
        print_f(
            c", \"tagged_fields\": %zu".as_ptr(),
            rt::va!((*this).tagged_fields_count.wrapping_mul(TAGGED_SIZE as usize)),
        );
        print_f(
            c", \"embedder_fields\": %zu".as_ptr(),
            rt::va!((*this).embedder_fields_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE as usize)),
        );
        print_f(
            c", \"inobject_smi_fields\": %zu".as_ptr(),
            rt::va!((*this).inobject_smi_fields_count.wrapping_mul(TAGGED_SIZE as usize)),
        );
        print_f(
            c", \"boxed_double_fields\": %zu".as_ptr(),
            rt::va!((*this).boxed_double_fields_count.wrapping_mul(DOUBLE_SIZE as usize)),
        );
        print_f(
            c", \"string_data\": %zu".as_ptr(),
            rt::va!((*this).string_data_count.wrapping_mul(TAGGED_SIZE as usize)),
        );
        print_f(
            c", \"other_raw_fields\": %zu".as_ptr(),
            rt::va!((*this).raw_fields_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize)),
        );
        print_f(c" }\n".as_ptr(), rt::va!());
        // bucket_sizes
        print_f(c"{ ".as_ptr(), rt::va!());
        Self::print_key_and_id(this, key, gc_count);
        print_f(c"\"type\": \"bucket_sizes\", \"sizes\": [ ".as_ptr(), rt::va!());
        for i in 0..Self::NUMBER_OF_BUCKETS {
            print_f(c"%d".as_ptr(), rt::va!(1i32 << (Self::FIRST_BUCKET_SHIFT + i)));
            if i != Self::NUMBER_OF_BUCKETS - 1 {
                print_f(c", ".as_ptr(), rt::va!());
            }
        }
        print_f(c" ] }\n".as_ptr(), rt::va!());
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SYMBOL_TYPE".as_ptr(),
            instance_types::SYMBOL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BIG_INT_BASE_TYPE".as_ptr(),
            instance_types::BIG_INT_BASE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::HEAP_NUMBER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ODDBALL_TYPE".as_ptr(),
            instance_types::ODDBALL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CALLABLE_TASK_TYPE".as_ptr(),
            instance_types::CALLABLE_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CALLBACK_TASK_TYPE".as_ptr(),
            instance_types::CALLBACK_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"LOAD_HANDLER_TYPE".as_ptr(),
            instance_types::LOAD_HANDLER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STORE_HANDLER_TYPE".as_ptr(),
            instance_types::STORE_HANDLER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ACCESSOR_PAIR_TYPE".as_ptr(),
            instance_types::ACCESSOR_PAIR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BREAK_POINT_TYPE".as_ptr(),
            instance_types::BREAK_POINT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BREAK_POINT_INFO_TYPE".as_ptr(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTECODE_WRAPPER_TYPE".as_ptr(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CALL_SITE_INFO_TYPE".as_ptr(),
            instance_types::CALL_SITE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CLASS_BOILERPLATE_TYPE".as_ptr(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CLASS_POSITIONS_TYPE".as_ptr(),
            instance_types::CLASS_POSITIONS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CODE_WRAPPER_TYPE".as_ptr(),
            instance_types::CODE_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ENUM_CACHE_TYPE".as_ptr(),
            instance_types::ENUM_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ERROR_STACK_DATA_TYPE".as_ptr(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_CELL_TYPE".as_ptr(),
            instance_types::FEEDBACK_CELL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MODULE_REQUEST_TYPE".as_ptr(),
            instance_types::MODULE_REQUEST_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROMISE_CAPABILITY_TYPE".as_ptr(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROMISE_REACTION_TYPE".as_ptr(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_TYPE".as_ptr(),
            instance_types::SCRIPT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STACK_FRAME_INFO_TYPE".as_ptr(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STACK_TRACE_INFO_TYPE".as_ptr(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TUPLE2_TYPE".as_ptr(),
            instance_types::TUPLE2_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"IR_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::IR_REG_EXP_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTECODE_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(this, key, gc_count, c"CODE_TYPE".as_ptr(), instance_types::CODE_TYPE as i32);
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEBUG_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INTERPRETER_DATA_TYPE".as_ptr(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INSTRUCTION_STREAM_TYPE".as_ptr(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TRUSTED_FOREIGN_TYPE".as_ptr(),
            instance_types::TRUSTED_FOREIGN_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_IMPORT_DATA_TYPE".as_ptr(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(this, key, gc_count, c"MAP_TYPE".as_ptr(), instance_types::MAP_TYPE as i32);
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FOREIGN_TYPE".as_ptr(),
            instance_types::FOREIGN_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"HASH_TABLE_TYPE".as_ptr(),
            instance_types::HASH_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::NAME_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TRANSITION_ARRAY_TYPE".as_ptr(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTE_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"AWAIT_CONTEXT_TYPE".as_ptr(),
            instance_types::AWAIT_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            instance_types::BLOCK_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            instance_types::CATCH_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            instance_types::EVAL_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MODULE_CONTEXT_TYPE".as_ptr(),
            instance_types::MODULE_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            instance_types::NATIVE_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WITH_CONTEXT_TYPE".as_ptr(),
            instance_types::WITH_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SYNTHETIC_MODULE_TYPE".as_ptr(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ACCESSOR_INFO_TYPE".as_ptr(),
            instance_types::ACCESSOR_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ALLOCATION_SITE_TYPE".as_ptr(),
            instance_types::ALLOCATION_SITE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ARRAY_LIST_TYPE".as_ptr(),
            instance_types::ARRAY_LIST_TYPE as i32,
        );
        Self::print_instance_type_json(this, key, gc_count, c"CELL_TYPE".as_ptr(), instance_types::CELL_TYPE as i32);
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CONTEXT_CELL_TYPE".as_ptr(),
            instance_types::CONTEXT_CELL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"COVERAGE_INFO_TYPE".as_ptr(),
            instance_types::COVERAGE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_METADATA_TYPE".as_ptr(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_TYPE".as_ptr(),
            instance_types::FEEDBACK_VECTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FILLER_TYPE".as_ptr(),
            instance_types::FILLER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FREE_SPACE_TYPE".as_ptr(),
            instance_types::FREE_SPACE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(this, key, gc_count, c"HOLE_TYPE".as_ptr(), instance_types::HOLE_TYPE as i32);
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INTERCEPTOR_INFO_TYPE".as_ptr(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::PREPARSE_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROPERTY_ARRAY_TYPE".as_ptr(),
            instance_types::PROPERTY_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROPERTY_CELL_TYPE".as_ptr(),
            instance_types::PROPERTY_CELL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCOPE_INFO_TYPE".as_ptr(),
            instance_types::SCOPE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SORT_STATE_TYPE".as_ptr(),
            instance_types::SORT_STATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_FUNC_REF_TYPE".as_ptr(),
            instance_types::WASM_FUNC_REF_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_NULL_TYPE".as_ptr(),
            instance_types::WASM_NULL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_RESUME_DATA_TYPE".as_ptr(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_STACK_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TYPE_INFO_TYPE".as_ptr(),
            instance_types::WASM_TYPE_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
            instance_types::WEAK_ARRAY_LIST_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WEAK_CELL_TYPE".as_ptr(),
            instance_types::WEAK_CELL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_ARRAY_TYPE".as_ptr(),
            instance_types::WASM_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_STRUCT_TYPE".as_ptr(),
            instance_types::WASM_STRUCT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PROXY_TYPE".as_ptr(),
            instance_types::JS_PROXY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_PROXY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_API_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MAP_TYPE".as_ptr(),
            instance_types::JS_MAP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SET_TYPE".as_ptr(),
            instance_types::JS_SET_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PROMISE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_WEAK_MAP_TYPE".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_WEAK_SET_TYPE".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_TYPE".as_ptr(),
            instance_types::JS_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_COLLATOR_TYPE".as_ptr(),
            instance_types::JS_COLLATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DATE_TYPE".as_ptr(),
            instance_types::JS_DATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_DURATION_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ERROR_TYPE".as_ptr(),
            instance_types::JS_ERROR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_LIST_FORMAT_TYPE".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_LOCALE_TYPE".as_ptr(),
            instance_types::JS_LOCALE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_PLURAL_RULES_TYPE".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_RAW_JSON_TYPE".as_ptr(),
            instance_types::JS_RAW_JSON_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SEGMENTER_TYPE".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SEGMENTS_TYPE".as_ptr(),
            instance_types::JS_SEGMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_SHADOW_REALM_TYPE".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_WEAK_REF_TYPE".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TAG_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TAG_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTECODE_HANDLER".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_HANDLER as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FOR_TESTING".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FOR_TESTING_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING_JS as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BUILTIN".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BUILTIN as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REGEXP".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_FUNCTION as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TO_CAPI_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_CAPI_FUNCTION as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_TO_JS_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_JS_FUNCTION as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_TO_WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_TO_WASM_FUNCTION as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"C_WASM_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::C_WASM_ENTRY as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"INTERPRETED_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::INTERPRETED_FUNCTION as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BASELINE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BASELINE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAGLEV".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAGLEV as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"TURBOFAN_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::TURBOFAN_JS as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASM_STACK_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_STACK_ENTRY as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ARRAY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BOILERPLATE_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"COW_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::COW_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEOPTIMIZATION_DATA_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEPENDENT_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPENDENT_CODE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"EMBEDDED_OBJECT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::EMBEDDED_OBJECT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ENUM_KEYS_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_KEYS_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"ENUM_INDICES_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_INDICES_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"GLOBAL_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"GLOBAL_PROPERTIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_PROPERTIES_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_COLLECTION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_COLLECTION_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_DEPRECATED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DEPRECATED_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"MAP_STABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_STABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"NUMBER_STRING_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::NUMBER_STRING_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_ELEMENTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_TO_CODE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"OTHER_CONTEXT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OTHER_CONTEXT_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"PROTOTYPE_USERS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_USERS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"RELOC_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RELOC_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"RETAINED_MAPS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RETAINED_MAPS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_LIST_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_LIST_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_INFOS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_INFOS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SERIALIZED_OBJECTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SERIALIZED_OBJECTS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STRING_SPLIT_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_SPLIT_CACHE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"SOURCE_POSITION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE as i32,
        );
        Self::print_instance_type_json(
            this,
            key,
            gc_count,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE as i32,
        );
        if (*V8_FLAGS.p()).trace_gc_object_stats_all_objects.to_bool() {
            let print_objects =
                ObjectStatsPrintJSONClosure { this_: this, key: &raw mut key, gc_count: &raw mut gc_count };
            ObjectStatsPrintJSONClosure::call(
                &raw const print_objects,
                c"main".as_ptr(),
                &raw mut (*this).objects_main,
            );
            ObjectStatsPrintJSONClosure::call(
                &raw const print_objects,
                c"trusted".as_ptr(),
                &raw mut (*this).objects_trusted,
            );
            ObjectStatsPrintJSONClosure::call(
                &raw const print_objects,
                c"code".as_ptr(),
                &raw mut (*this).objects_code,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsPrintJSONClosure {
    pub this_: *mut ObjectStats,
    pub key: *mut *const i8,
    pub gc_count: *mut StrongAlias<GCEpochTag, u32>,
}

impl ObjectStatsPrintJSONClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, cage: *const i8, objects: *mut VectorObjectData) {
        sort_with_comp::<
            __wrap_iter<*mut ObjectStatsObjectData>,
            ObjectStatsPrintJSONClosureObjectData,
            *mut ObjectStatsObjectData,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut ObjectStatsObjectData>>,
        >(
            VectorObjectData::begin(objects),
            VectorObjectData::end(objects),
            ObjectStatsPrintJSONClosureObjectData { _empty: 0 },
        );
        print_f(c"{ ".as_ptr(), rt::va!());
        ObjectStats::print_key_and_id((*this).this_, *(*this).key, *(*this).gc_count);
        print_f(c"\"type\": \"objects\", \"cage\": \"%s\", \"data\": [".as_ptr(), rt::va!(cage));
        let mut first = true;
        let mut prev_address: u32 = 0;
        for data in rt::each(VectorObjectData::begin(objects).__i, VectorObjectData::end(objects).__i) {
            if (*data).address == prev_address {
                continue;
            }
            if !first {
                print_f(c",".as_ptr(), rt::va!());
            }
            print_f(c"[%u, %zu, %d]".as_ptr(), rt::va!((*data).address, (*data).size, (*data).type_));
            prev_address = (*data).address;
            first = false;
        }
        print_f(c"] }\n".as_ptr(), rt::va!());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsPrintJSONClosureObjectData {
    pub _empty: u8,
}

impl ObjectStatsPrintJSONClosureObjectData {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ObjectStatsObjectData, b: *const ObjectStatsObjectData) -> bool {
        // Sort by increasing address, increasing type, and decreasing
        // size, in that order. Same address and increasing type will
        // flush out virtual objects that overlap a real object, like
        // wasted descriptor array space.
        if (*a).address == (*b).address {
            if (*a).type_ == (*b).type_ {
                return (*a).size > (*b).size;
            }
            return (*a).type_ < (*b).type_;
        }
        (*a).address < (*b).address
    }
}

impl Call<*const ObjectStatsObjectData, *const ObjectStatsObjectData, bool> for ObjectStatsPrintJSONClosureObjectData {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const ObjectStatsObjectData, b: *const ObjectStatsObjectData) -> bool {
        ObjectStatsPrintJSONClosureObjectData::call(this, a, b)
    }
}

impl ObjectStats {
    #[inline(never)]
    pub unsafe fn dump_instance_type_data(
        this: *mut Self,
        stream: *mut basic_stringstream,
        name: *const i8,
        index: i32,
    ) {
        print_str(
            print_str(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"".as_ptr(),
                ),
                name,
            ),
            c"\":{".as_ptr(),
        );
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"type\":".as_ptr(),
                ),
                index,
            ),
            c",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"overall\":".as_ptr(),
                ),
                *(&raw mut (*this).object_sizes as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"count\":".as_ptr(),
                ),
                *(&raw mut (*this).object_counts as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"over_allocated\":".as_ptr(),
                ),
                *(&raw mut (*this).over_allocated as *mut usize).offset(index as isize),
            ),
            c",".as_ptr(),
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\"histogram\":".as_ptr(),
        );
        dump_json_array(
            stream,
            (&raw mut (*this).size_histogram as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::NUMBER_OF_BUCKETS,
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c",\"over_allocated_histogram\":".as_ptr(),
        );
        dump_json_array(
            stream,
            (&raw mut (*this).over_allocated_histogram as *mut [usize; 16]).offset(index as isize) as *mut usize,
            Self::NUMBER_OF_BUCKETS,
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"},".as_ptr(),
        );
    }

    pub unsafe fn dump(this: *mut Self, stream: *mut basic_stringstream) {
        let time = Isolate::time_millis_since_init(Self::isolate(this));
        let gc_count = Heap::gc_count(Self::heap(this));
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"{".as_ptr(),
        );
        print_str(
            basic_ostream::shl_void(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"isolate\":\"".as_ptr(),
                ),
                Self::isolate(this) as *const rt::c_void,
            ),
            c"\",".as_ptr(),
        );
        print_str(
            print_gc_epoch::<GCEpochTag>(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"id\":".as_ptr(),
                ),
                &raw const gc_count,
            ),
            c",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_f64(
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"\"time\":".as_ptr(),
                ),
                time,
            ),
            c",".as_ptr(),
        );
        // field_data
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\"field_data\":{".as_ptr(),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\"tagged_fields\":".as_ptr(),
            ),
            (*this).tagged_fields_count.wrapping_mul(TAGGED_SIZE as usize),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",\"embedder_fields\":".as_ptr(),
            ),
            (*this).embedder_fields_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE as usize),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",\"inobject_smi_fields\": ".as_ptr(),
            ),
            (*this).inobject_smi_fields_count.wrapping_mul(TAGGED_SIZE as usize),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",\"boxed_double_fields\": ".as_ptr(),
            ),
            (*this).boxed_double_fields_count.wrapping_mul(DOUBLE_SIZE as usize),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",\"string_data\": ".as_ptr(),
            ),
            (*this).string_data_count.wrapping_mul(TAGGED_SIZE as usize),
        );
        basic_ostream::shl_usize(
            print_str(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c",\"other_raw_fields\":".as_ptr(),
            ),
            (*this).raw_fields_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize),
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"}, ".as_ptr(),
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\"bucket_sizes\":[".as_ptr(),
        );
        for i in 0..Self::NUMBER_OF_BUCKETS {
            basic_ostream::shl_i32(
                (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                1 << (Self::FIRST_BUCKET_SHIFT + i),
            );
            if i != Self::NUMBER_OF_BUCKETS - 1 {
                print_str(
                    (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c",".as_ptr(),
                );
            }
        }
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"],".as_ptr(),
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\"type_data\":{".as_ptr(),
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CONS_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SLICED_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"THIN_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CONS_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SLICED_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"THIN_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".as_ptr(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"SYMBOL_TYPE".as_ptr(), instance_types::SYMBOL_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"BIG_INT_BASE_TYPE".as_ptr(),
            instance_types::BIG_INT_BASE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::HEAP_NUMBER_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"ODDBALL_TYPE".as_ptr(), instance_types::ODDBALL_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ASYNC_RESUME_TASK_TYPE".as_ptr(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CALLABLE_TASK_TYPE".as_ptr(),
            instance_types::CALLABLE_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CALLBACK_TASK_TYPE".as_ptr(),
            instance_types::CALLBACK_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".as_ptr(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"LOAD_HANDLER_TYPE".as_ptr(),
            instance_types::LOAD_HANDLER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STORE_HANDLER_TYPE".as_ptr(),
            instance_types::STORE_HANDLER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ACCESS_CHECK_INFO_TYPE".as_ptr(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ACCESSOR_PAIR_TYPE".as_ptr(),
            instance_types::ACCESSOR_PAIR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".as_ptr(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ASYNC_GENERATOR_REQUEST_TYPE".as_ptr(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BREAK_POINT_TYPE".as_ptr(),
            instance_types::BREAK_POINT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BREAK_POINT_INFO_TYPE".as_ptr(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTECODE_WRAPPER_TYPE".as_ptr(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CALL_SITE_INFO_TYPE".as_ptr(),
            instance_types::CALL_SITE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CLASS_BOILERPLATE_TYPE".as_ptr(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CLASS_POSITIONS_TYPE".as_ptr(),
            instance_types::CLASS_POSITIONS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CODE_WRAPPER_TYPE".as_ptr(),
            instance_types::CODE_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ENUM_CACHE_TYPE".as_ptr(),
            instance_types::ENUM_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ERROR_STACK_DATA_TYPE".as_ptr(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_CELL_TYPE".as_ptr(),
            instance_types::FEEDBACK_CELL_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".as_ptr(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MODULE_REQUEST_TYPE".as_ptr(),
            instance_types::MODULE_REQUEST_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROMISE_CAPABILITY_TYPE".as_ptr(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROMISE_REACTION_TYPE".as_ptr(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".as_ptr(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".as_ptr(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REG_EXP_DATA_WRAPPER_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"SCRIPT_TYPE".as_ptr(), instance_types::SCRIPT_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_OR_MODULE_TYPE".as_ptr(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STACK_FRAME_INFO_TYPE".as_ptr(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STACK_TRACE_INFO_TYPE".as_ptr(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".as_ptr(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"TUPLE2_TYPE".as_ptr(), instance_types::TUPLE2_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_EXCEPTION_TAG_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".as_ptr(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::REG_EXP_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ATOM_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"IR_REG_EXP_DATA_TYPE".as_ptr(),
            instance_types::IR_REG_EXP_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".as_ptr(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTECODE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTECODE_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"CODE_TYPE".as_ptr(), instance_types::CODE_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEBUG_INFO_TYPE".as_ptr(),
            instance_types::DEBUG_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INTERPRETER_DATA_TYPE".as_ptr(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_DISPATCH_TABLE_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_INTERNAL_FUNCTION_TYPE".as_ptr(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_SUSPENDER_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".as_ptr(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTECTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TRUSTED_BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TRUSTED_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INSTRUCTION_STREAM_TYPE".as_ptr(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TRUSTED_FOREIGN_TYPE".as_ptr(),
            instance_types::TRUSTED_FOREIGN_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".as_ptr(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_IMPORT_DATA_TYPE".as_ptr(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"MAP_TYPE".as_ptr(), instance_types::MAP_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_CUSTOM_MAP_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"FOREIGN_TYPE".as_ptr(), instance_types::FOREIGN_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"HASH_TABLE_TYPE".as_ptr(),
            instance_types::HASH_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EPHEMERON_HASH_TABLE_TYPE".as_ptr(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"GLOBAL_DICTIONARY_TYPE".as_ptr(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::NAME_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".as_ptr(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REGISTERED_SYMBOL_TABLE_TYPE".as_ptr(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SIMPLE_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".as_ptr(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WEAK_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TRANSITION_ARRAY_TYPE".as_ptr(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTE_ARRAY_TYPE".as_ptr(),
            instance_types::BYTE_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".as_ptr(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FIXED_DOUBLE_ARRAY_TYPE".as_ptr(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".as_ptr(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REG_EXP_MATCH_INFO_TYPE".as_ptr(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".as_ptr(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".as_ptr(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"AWAIT_CONTEXT_TYPE".as_ptr(),
            instance_types::AWAIT_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BLOCK_CONTEXT_TYPE".as_ptr(),
            instance_types::BLOCK_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CATCH_CONTEXT_TYPE".as_ptr(),
            instance_types::CATCH_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".as_ptr(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EVAL_CONTEXT_TYPE".as_ptr(),
            instance_types::EVAL_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FUNCTION_CONTEXT_TYPE".as_ptr(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MODULE_CONTEXT_TYPE".as_ptr(),
            instance_types::MODULE_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"NATIVE_CONTEXT_TYPE".as_ptr(),
            instance_types::NATIVE_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_CONTEXT_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WITH_CONTEXT_TYPE".as_ptr(),
            instance_types::WITH_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_BITSET_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_RANGE_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_UNION_TYPE_TYPE".as_ptr(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SMALL_ORDERED_HASH_MAP_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SMALL_ORDERED_HASH_SET_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FUNCTION_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".as_ptr(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SOURCE_TEXT_MODULE_TYPE".as_ptr(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SYNTHETIC_MODULE_TYPE".as_ptr(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ACCESSOR_INFO_TYPE".as_ptr(),
            instance_types::ACCESSOR_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ALLOCATION_SITE_TYPE".as_ptr(),
            instance_types::ALLOCATION_SITE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ARRAY_LIST_TYPE".as_ptr(),
            instance_types::ARRAY_LIST_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"CELL_TYPE".as_ptr(), instance_types::CELL_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"CONTEXT_CELL_TYPE".as_ptr(),
            instance_types::CONTEXT_CELL_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"COVERAGE_INFO_TYPE".as_ptr(),
            instance_types::COVERAGE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CPP_GCMANAGED_BASE_TYPE".as_ptr(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DOUBLE_STRING_CACHE_TYPE".as_ptr(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EMBEDDER_DATA_ARRAY_TYPE".as_ptr(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_METADATA_TYPE".as_ptr(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_TYPE".as_ptr(),
            instance_types::FEEDBACK_VECTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"FILLER_TYPE".as_ptr(), instance_types::FILLER_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"FREE_SPACE_TYPE".as_ptr(),
            instance_types::FREE_SPACE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"HASH_SEED_WRAPPER_TYPE".as_ptr(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"HOLE_TYPE".as_ptr(), instance_types::HOLE_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"INTERCEPTOR_INFO_TYPE".as_ptr(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MEGA_DOM_HANDLER_TYPE".as_ptr(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".as_ptr(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PREPARSE_DATA_TYPE".as_ptr(),
            instance_types::PREPARSE_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROPERTY_ARRAY_TYPE".as_ptr(),
            instance_types::PROPERTY_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROPERTY_CELL_TYPE".as_ptr(),
            instance_types::PROPERTY_CELL_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCOPE_INFO_TYPE".as_ptr(),
            instance_types::SCOPE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_CONTEXT_TABLE_TYPE".as_ptr(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SORT_STATE_TYPE".as_ptr(),
            instance_types::SORT_STATE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SWISS_NAME_DICTIONARY_TYPE".as_ptr(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".as_ptr(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_CONTINUATION_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_FAST_API_CALL_DATA_TYPE".as_ptr(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_FUNC_REF_TYPE".as_ptr(),
            instance_types::WASM_FUNC_REF_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"WASM_NULL_TYPE".as_ptr(), instance_types::WASM_NULL_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_RESUME_DATA_TYPE".as_ptr(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_STACK_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_STRING_VIEW_ITER_TYPE".as_ptr(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TYPE_INFO_TYPE".as_ptr(),
            instance_types::WASM_TYPE_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WEAK_ARRAY_LIST_TYPE".as_ptr(),
            instance_types::WEAK_ARRAY_LIST_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"WEAK_CELL_TYPE".as_ptr(), instance_types::WEAK_CELL_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_ARRAY_TYPE".as_ptr(),
            instance_types::WASM_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_STRUCT_TYPE".as_ptr(),
            instance_types::WASM_STRUCT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_PROXY_TYPE".as_ptr(), instance_types::JS_PROXY_TYPE as i32);
        Self::dump_instance_type_data(this, stream, c"JS_OBJECT_TYPE".as_ptr(), instance_types::JS_OBJECT_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".as_ptr(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_GLOBAL_PROXY_TYPE".as_ptr(),
            instance_types::JS_GLOBAL_PROXY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SPECIAL_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_PRIMITIVE_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_API_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".as_ptr(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_DATA_VIEW_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".as_ptr(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".as_ptr(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARRAY_BUFFER_TYPE".as_ptr(),
            instance_types::JS_ARRAY_BUFFER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_CLASS_CONSTRUCTOR_TYPE".as_ptr(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_BOUND_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_WRAPPED_FUNCTION_TYPE".as_ptr(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_OBJECT_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_PROMISE_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_REG_EXP_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SET_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".as_ptr(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_DROP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_MAP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".as_ptr(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MAP_KEY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MAP_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SET_VALUE_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".as_ptr(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".as_ptr(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_MAP_TYPE".as_ptr(), instance_types::JS_MAP_TYPE as i32);
        Self::dump_instance_type_data(this, stream, c"JS_SET_TYPE".as_ptr(), instance_types::JS_SET_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".as_ptr(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_PROMISE_TYPE".as_ptr(),
            instance_types::JS_PROMISE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_WEAK_MAP_TYPE".as_ptr(),
            instance_types::JS_WEAK_MAP_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_WEAK_SET_TYPE".as_ptr(),
            instance_types::JS_WEAK_SET_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARGUMENTS_OBJECT_TYPE".as_ptr(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_ARRAY_TYPE".as_ptr(), instance_types::JS_ARRAY_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARRAY_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_COLLATOR_TYPE".as_ptr(),
            instance_types::JS_COLLATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".as_ptr(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_DATE_TYPE".as_ptr(), instance_types::JS_DATE_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DATE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DISPLAY_NAMES_TYPE".as_ptr(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_DURATION_FORMAT_TYPE".as_ptr(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_ERROR_TYPE".as_ptr(), instance_types::JS_ERROR_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_EXTERNAL_OBJECT_TYPE".as_ptr(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_FINALIZATION_REGISTRY_TYPE".as_ptr(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_LIST_FORMAT_TYPE".as_ptr(),
            instance_types::JS_LIST_FORMAT_TYPE as i32,
        );
        Self::dump_instance_type_data(this, stream, c"JS_LOCALE_TYPE".as_ptr(), instance_types::JS_LOCALE_TYPE as i32);
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_MESSAGE_OBJECT_TYPE".as_ptr(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_NUMBER_FORMAT_TYPE".as_ptr(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_PLURAL_RULES_TYPE".as_ptr(),
            instance_types::JS_PLURAL_RULES_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_RAW_JSON_TYPE".as_ptr(),
            instance_types::JS_RAW_JSON_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_REG_EXP_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".as_ptr(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SEGMENT_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SEGMENTER_TYPE".as_ptr(),
            instance_types::JS_SEGMENTER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SEGMENTS_TYPE".as_ptr(),
            instance_types::JS_SEGMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_SHADOW_REALM_TYPE".as_ptr(),
            instance_types::JS_SHADOW_REALM_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_STRING_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_DURATION_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_INSTANT_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".as_ptr(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_V8_BREAK_ITERATOR_TYPE".as_ptr(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".as_ptr(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_WEAK_REF_TYPE".as_ptr(),
            instance_types::JS_WEAK_REF_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".as_ptr(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_EXCEPTION_PACKAGE_TYPE".as_ptr(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_GLOBAL_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_INSTANCE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_MEMORY_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_MODULE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_SUSPENDING_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TABLE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TAG_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_TAG_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_VALUE_OBJECT_TYPE".as_ptr(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTECODE_HANDLER".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_HANDLER as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FOR_TESTING".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FOR_TESTING_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING_JS as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BUILTIN".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BUILTIN as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REGEXP".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_FUNCTION as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TO_CAPI_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_CAPI_FUNCTION as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_TO_JS_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_JS_FUNCTION as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_TO_WASM_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_TO_WASM_FUNCTION as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"C_WASM_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::C_WASM_ENTRY as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"INTERPRETED_FUNCTION".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::INTERPRETED_FUNCTION as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BASELINE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BASELINE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAGLEV".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAGLEV as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"TURBOFAN_JS".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::TURBOFAN_JS as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASM_STACK_ENTRY".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_STACK_ENTRY as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ARRAY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BOILERPLATE_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"COW_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::COW_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEOPTIMIZATION_DATA_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEPENDENT_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPENDENT_CODE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"EMBEDDED_OBJECT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::EMBEDDED_OBJECT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ENUM_KEYS_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_KEYS_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"ENUM_INDICES_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_INDICES_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_HEADER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"GLOBAL_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"GLOBAL_PROPERTIES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_PROPERTIES_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_ARRAY_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_COLLECTION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_COLLECTION_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_OBJECT_BOILERPLATE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"JS_UNCOMPILED_FUNCTION_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_DEPRECATED_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DEPRECATED_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_PROTOTYPE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"MAP_STABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_STABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"NUMBER_STRING_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::NUMBER_STRING_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_ELEMENTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_ELEMENTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_TO_CODE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OPTIMIZED_CODE_LITERALS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"OTHER_CONTEXT_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OTHER_CONTEXT_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"PROTOTYPE_USERS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_USERS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"REGEXP_MULTIPLE_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"RELOC_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RELOC_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"RETAINED_MAPS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RETAINED_MAPS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_LIST_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_LIST_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_INFOS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_INFOS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SERIALIZED_OBJECTS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SERIALIZED_OBJECTS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STRING_SPLIT_CACHE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_SPLIT_CACHE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"SOURCE_POSITION_TABLE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE as i32,
        );
        Self::dump_instance_type_data(
            this,
            stream,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".as_ptr(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE as i32,
        );
        print_str(
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"\"END\":{}}}".as_ptr(),
        );
    }

    pub unsafe fn checkpoint_object_stats(this: *mut Self) {
        let _lock_guard =
            rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(OBJECT_STATS_MUTEX.p())));
        mem_copy(
            &raw mut (*this).object_counts_last_time as *mut rt::c_void,
            &raw mut (*this).object_counts as *const rt::c_void,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        mem_copy(
            &raw mut (*this).object_sizes_last_time as *mut rt::c_void,
            &raw mut (*this).object_sizes as *const rt::c_void,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        Self::clear_object_stats(this, false);
    }
}

pub unsafe fn log2_for_size(size: usize) -> i32 {
    (SIZET_SIZE * 8 - 1).wrapping_sub(count_leading_zeros_usize(size) as i32)
}

impl ObjectStats {
    pub unsafe fn histogram_index_from_size(this: *mut Self, size: usize) -> i32 {
        if size == 0 {
            return 0;
        }
        log2_for_size(size)
            .wrapping_add(1)
            .wrapping_sub(Self::FIRST_BUCKET_SHIFT)
            .max(0)
            .min(Self::LAST_VALUE_BUCKET_INDEX)
    }

    pub unsafe fn record_object(this: *mut Self, mut obj: TaggedHeapObject, type_: i32, size: usize) {
        if !(*V8_FLAGS.p()).trace_gc_object_stats_all_objects.to_bool() {
            return;
        }
        if obj.is_null() {
            return;
        }
        if TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::is_in_main_cage_base(&raw mut obj.base) {
            VectorObjectData::emplace_back_move(
                &raw mut (*this).objects_main,
                &mut ObjectStatsObjectData {
                    address: V8HeapCompressionSchemeImpl::<MainCage>::compress_object(obj.address()),
                    size,
                    type_,
                },
            );
        } else if TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, usize>::is_in_trusted_cage_base(
            &raw mut obj.base,
        ) {
            VectorObjectData::emplace_back_move(
                &raw mut (*this).objects_trusted,
                &mut ObjectStatsObjectData {
                    address: V8HeapCompressionSchemeImpl::<TrustedCage>::compress_object(obj.address()),
                    size,
                    type_,
                },
            );
        } else {
            VectorObjectData::emplace_back_move(
                &raw mut (*this).objects_code,
                &mut ObjectStatsObjectData {
                    address: ExternalCodeCompressionScheme::compress_object(obj.address()),
                    size,
                    type_,
                },
            );
        }
    }

    pub unsafe fn record_object_stats(
        this: *mut Self,
        obj: TaggedHeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        let _cmp = cmp_le_impl(type_, instance_types::LAST_TYPE);
        rt::check!(_cmp, v8_fatal, c"type <= LAST_TYPE");
        let p = (&raw mut (*this).object_counts as *mut usize).offset(type_ as isize);
        *p = (*p).wrapping_add(1);
        let p_2 = (&raw mut (*this).object_sizes as *mut usize).offset(type_ as isize);
        *p_2 = (*p_2).wrapping_add(size);
        let p_3 = ((&raw mut (*this).size_histogram as *mut [usize; 16]).offset(type_ as isize) as *mut usize)
            .offset(Self::histogram_index_from_size(this, size) as isize);
        *p_3 = (*p_3).wrapping_add(1);
        let p_4 = (&raw mut (*this).over_allocated as *mut usize).offset(type_ as isize);
        *p_4 = (*p_4).wrapping_add(over_allocated);
        let p_5 = ((&raw mut (*this).over_allocated_histogram as *mut [usize; 16]).offset(type_ as isize)
            as *mut usize)
            .offset(Self::histogram_index_from_size(this, size) as isize);
        *p_5 = (*p_5).wrapping_add(1);
        Self::record_object(this, obj, type_ as i32, size);
    }

    pub unsafe fn record_virtual_object_stats(
        this: *mut Self,
        obj: TaggedHeapObject,
        type_enum: VirtualInstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        let type_ = Self::FIRST_VIRTUAL_TYPE.wrapping_add(type_enum as i32);
        let p = (&raw mut (*this).object_counts as *mut usize).offset(type_ as isize);
        *p = (*p).wrapping_add(1);
        let p_2 = (&raw mut (*this).object_sizes as *mut usize).offset(type_ as isize);
        *p_2 = (*p_2).wrapping_add(size);
        let p_3 = ((&raw mut (*this).size_histogram as *mut [usize; 16]).offset(type_ as isize) as *mut usize)
            .offset(Self::histogram_index_from_size(this, size) as isize);
        *p_3 = (*p_3).wrapping_add(1);
        let p_4 = (&raw mut (*this).over_allocated as *mut usize).offset(type_ as isize);
        *p_4 = (*p_4).wrapping_add(over_allocated);
        let p_5 = ((&raw mut (*this).over_allocated_histogram as *mut [usize; 16]).offset(type_ as isize)
            as *mut usize)
            .offset(Self::histogram_index_from_size(this, size) as isize);
        *p_5 = (*p_5).wrapping_add(1);
        Self::record_object(this, obj, type_, size);
    }

    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Heap::isolate(Self::heap(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsCollectorImpl {
    pub heap: *mut Heap,
    pub stats: *mut ObjectStats,
    pub marking_state: *mut NonAtomicMarkingState,
    pub virtual_objects: UnorderedSetKeyEqualSafe,
    pub external_resources: UnorderedSetUsize,
    pub field_stats_collector: FieldStatsCollector,
}

impl ObjectStatsCollectorImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FieldStatsCollector::destroy(&raw mut (*this).field_stats_collector);
        UnorderedSetUsize::destroy(&raw mut (*this).external_resources);
        UnorderedSetKeyEqualSafe::destroy(&raw mut (*this).virtual_objects);
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ObjectStatsCollectorImplPhase {
    Phase0,
    Phase1,
    Phase2,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CollectFieldStats {
    No,
    Yes,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CowMode {
    CheckCow,
    IgnoreCow,
}

impl ObjectStatsCollectorImplPhase {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn phase(number: u32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ObjectStatsCollectorImpl {
    pub const NUMBER_OF_PHASES: i32 = ObjectStatsCollectorImplPhase::Phase2 as i32 + 1;

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { Heap::isolate((*this).heap) }
}

impl rt::Destroy for ObjectStatsCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectStatsCollectorImpl) { ObjectStatsCollectorImpl::destroy(this) }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap, stats: *mut ObjectStats) {
        (*this).heap = heap;
        (*this).stats = stats;
        (*this).marking_state = Heap::non_atomic_marking_state(heap);
        (*this).virtual_objects = UnorderedSetKeyEqualSafe::new();
        (*this).external_resources = UnorderedSetUsize::new();
        (*this).field_stats_collector = FieldStatsCollector::new(
            (*this).heap,
            &raw mut (*stats).tagged_fields_count,
            &raw mut (*stats).embedder_fields_count,
            &raw mut (*stats).inobject_smi_fields_count,
            &raw mut (*stats).boxed_double_fields_count,
            &raw mut (*stats).string_data_count,
            &raw mut (*stats).raw_fields_count,
        );
    }

    /// Blocklist for objects that should not be recorded using
    /// VirtualObjectStats and record_simple_virtual_object_stats. For recording those
    /// objects dispatch to the low level ObjectStats::record_object_stats manually.
    pub unsafe fn should_record_object(this: *mut Self, obj: TaggedHeapObject, check_cow_array: CowMode) -> bool {
        if is_fixed_array_exact_heap_object(obj) {
            let fixed_array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj);
            let cow_check = matches!(check_cow_array, CowMode::IgnoreCow)
                || !Self::is_cow_array(this, <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(fixed_array));
            return Self::can_record_fixed_array(
                this,
                <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(fixed_array),
            ) && cow_check;
        }
        if obj.base.safe_equals(ReadOnlyRoots::from_heap((*this).heap).empty_property_array().base.base.base) {
            return false;
        }
        true
    }

    /// For HashTable it is possible to compute over allocated memory.
    pub unsafe fn record_hash_table_virtual_object_stats_global_dictionary(
        this: *mut Self,
        parent: TaggedHeapObject,
        hash_table: Tagged<GlobalDictionary>,
        type_: VirtualInstanceType,
    ) {
        let over_allocated = (HashTableBase::capacity(hash_table.arrow() as *const HashTableBase).wrapping_sub(
            HashTableBase::number_of_elements(hash_table.arrow() as *const HashTableBase)
                .wrapping_add(HashTableBase::number_of_deleted_elements(hash_table.arrow() as *const HashTableBase)),
        ) * HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE as u32)
            .wrapping_mul(TAGGED_SIZE as u32) as usize;
        Self::record_virtual_object_stats(
            this,
            parent,
            hash_table.base,
            type_,
            HeapObject::size(hash_table.arrow() as *const HeapObject) as usize,
            over_allocated,
            CowMode::CheckCow,
        );
    }

    pub unsafe fn record_hash_table_virtual_object_stats<Dictionary: Copy, const N: i32>(
        this: *mut Self,
        parent: TaggedHeapObject,
        hash_table: Tagged<Dictionary>,
        type_: VirtualInstanceType,
    ) {
        let over_allocated = HashTableBase::capacity(hash_table.arrow() as *const HashTableBase)
            .wrapping_sub(
                HashTableBase::number_of_elements(hash_table.arrow() as *const HashTableBase).wrapping_add(
                    HashTableBase::number_of_deleted_elements(hash_table.arrow() as *const HashTableBase),
                ),
            )
            .wrapping_mul(N as u32)
            .wrapping_mul(TAGGED_SIZE as u32) as usize;
        Self::record_virtual_object_stats(
            this,
            parent,
            hash_table.base,
            type_,
            HeapObject::size(hash_table.arrow() as *const HeapObject) as usize,
            over_allocated,
            CowMode::CheckCow,
        );
    }

    /// Gets size from |ob| and assumes no over allocating.
    pub unsafe fn record_simple_virtual_object_stats(
        this: *mut Self,
        parent: TaggedHeapObject,
        obj: TaggedHeapObject,
        type_: VirtualInstanceType,
    ) -> bool {
        Self::record_virtual_object_stats(
            this,
            parent,
            obj,
            type_,
            HeapObject::size(obj.arrow()) as usize,
            ObjectStats::NO_OVER_ALLOCATION,
            CowMode::CheckCow,
        )
    }

    /// Records space wasted for property details and value (field type) slots
    /// in DescriptorArrays.
    pub unsafe fn record_potential_descriptor_array_savings_stats(this: *mut Self, obj: Tagged<DescriptorArray>) {
        // The caller ensures that these stats were not recorded for this object yet.

        let mut wasted_value_slots_count = DescriptorArray::number_of_slack_descriptors(obj.arrow()) as i32;
        let mut range = InternalIndexRange::new(DescriptorArray::number_of_descriptors(obj.arrow()) as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let i = InternalIndex::deref(&raw mut begin);
                if !DescriptorArray::is_initialized_descriptor(obj.arrow(), i) {
                    // This is a half-initialized DescriptorArray, don't read from it.
                    return;
                }
                let details = DescriptorArray::get_details(obj.arrow(), i);
                if !matches!(details.location(), PropertyLocation::Field) {
                    break 'next;
                }
                let field_type = DescriptorArray::get_field_type(obj.arrow(), i);
                if is_any(field_type) {
                    wasted_value_slots_count = wasted_value_slots_count.wrapping_add(1);
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        if wasted_value_slots_count == 0 {
            return;
        }
        let wasted_value_slots_size = wasted_value_slots_count.wrapping_mul(TAGGED_SIZE);
        ObjectStats::record_virtual_object_stats(
            (*this).stats,
            obj.base,
            VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
            wasted_value_slots_size as usize,
            ObjectStats::NO_OVER_ALLOCATION,
        );
        // It should be possible to pack PropertyDetails into one byte.
        let wasted_details_space = DescriptorArray::number_of_all_descriptors(obj.arrow()) as i32 * (TAGGED_SIZE - 1);
        ObjectStats::record_virtual_object_stats(
            (*this).stats,
            obj.base,
            VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
            wasted_details_space as usize,
            ObjectStats::NO_OVER_ALLOCATION,
        );
    }

    pub unsafe fn record_virtual_object_stats(
        this: *mut Self,
        parent: TaggedHeapObject,
        obj: TaggedHeapObject,
        type_: VirtualInstanceType,
        size: usize,
        over_allocated: usize,
        check_cow_array: CowMode,
    ) -> bool {
        check_lt_3!(over_allocated, size, c"over_allocated < size");
        if !Self::same_liveness(this, parent, obj) || !Self::should_record_object(this, obj, check_cow_array) {
            return false;
        }
        if eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            UnorderedSetKeyEqualSafe::find(&raw mut (*this).virtual_objects, &raw const obj),
            UnorderedSetKeyEqualSafe::end(&raw mut (*this).virtual_objects),
        ) {
            UnorderedSetKeyEqualSafe::insert_x(&raw mut (*this).virtual_objects, &raw const obj);
            ObjectStats::record_virtual_object_stats((*this).stats, obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn record_external_resource_stats(
        this: *mut Self,
        resource: usize,
        type_: VirtualInstanceType,
        size: usize,
    ) {
        if eq_hash_const_iterator::<usize, usize>(
            UnorderedSetUsize::find(&raw mut (*this).external_resources, &raw const resource),
            UnorderedSetUsize::end(&raw mut (*this).external_resources),
        ) {
            UnorderedSetUsize::insert_x(&raw mut (*this).external_resources, &raw const resource);
            ObjectStats::record_virtual_object_stats((*this).stats, TaggedHeapObject::new(), type_, size, 0);
        }
    }

    /// Details.
    pub unsafe fn record_virtual_allocation_site_details(this: *mut Self, site: Tagged<AllocationSite>) {
        if !AllocationSite::points_to_literal(site.arrow()) {
            return;
        }
        let boilerplate = AllocationSite::boilerplate(site.arrow());
        if is_js_array_heap_object(boilerplate.base) {
            Self::record_simple_virtual_object_stats(
                this,
                site.base,
                boilerplate.base,
                VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE,
            );
            // Array boilerplates cannot have properties.
        } else {
            Self::record_virtual_object_stats(
                this,
                site.base,
                boilerplate.base,
                VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE,
                HeapObject::size(boilerplate.arrow() as *const HeapObject) as usize,
                ObjectStats::NO_OVER_ALLOCATION,
                CowMode::CheckCow,
            );
            if JSReceiver::has_fast_properties(boilerplate.arrow() as *const JSReceiver) {
                // We'll mis-classify the empty_property_array here. Given that there is a
                // single instance, this is negligible.
                let properties = JSReceiver::property_array(boilerplate.arrow() as *const JSReceiver);
                Self::record_simple_virtual_object_stats(
                    this,
                    site.base,
                    properties.base,
                    VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE,
                );
            } else {
                let properties = JSReceiver::property_dictionary(boilerplate.arrow() as *const JSReceiver);
                Self::record_simple_virtual_object_stats(
                    this,
                    site.base,
                    properties.base,
                    VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
                );
            }
        }
        let elements = JSObject::elements(boilerplate.arrow());
        Self::record_simple_virtual_object_stats(
            this,
            site.base,
            elements.base,
            VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE,
        );
    }

    pub unsafe fn record_virtual_function_template_info_details(this: *mut Self, fti: Tagged<FunctionTemplateInfo>) {
        // named_property_handler and indexed_property_handler are recorded as
        // INTERCEPTOR_INFO_TYPE.
        if !is_undefined(FunctionTemplateInfo::get_instance_call_handler(fti.arrow()).base) {
            Self::record_simple_virtual_object_stats(
                this,
                fti.base,
                cast::<
                    TaggedUndefinedUnionFunctionTemplateInfo,
                    Tagged<FunctionTemplateInfo>,
                    FunctionTemplateInfo,
                    Union<Undefined, FunctionTemplateInfo>,
                >(FunctionTemplateInfo::get_instance_call_handler(fti.arrow()))
                .base,
                VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
            );
        }
    }

    pub unsafe fn record_virtual_js_global_object_details(this: *mut Self, object: Tagged<JSGlobalObject>) {
        // Properties.
        let properties = JSGlobalObject::global_dictionary(object.arrow(), ACQUIRE_LOAD);
        Self::record_hash_table_virtual_object_stats_global_dictionary(
            this,
            object.base,
            properties,
            VirtualInstanceType::GLOBAL_PROPERTIES_TYPE,
        );
        // Elements.
        let elements = JSObject::elements(object.arrow() as *const JSObject);
        Self::record_simple_virtual_object_stats(
            this,
            object.base,
            elements.base,
            VirtualInstanceType::GLOBAL_ELEMENTS_TYPE,
        );
    }

    pub unsafe fn record_virtual_js_object_details(this: *mut Self, object: Tagged<JSObject>) {
        // JSGlobalObject is recorded separately.
        if is_js_global_object_heap_object(object.base) {
            return;
        }
        // Uncompiled JSFunction has a separate type.
        if is_js_function_heap_object(object.base)
            && !JSFunction::is_compiled(
                cast::<Tagged<JSObject>, Tagged<JSFunction>, JSFunction, JSObject>(object).arrow(),
                IsolateForSandbox::new::<Isolate>(Self::isolate(this)),
            )
        {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                object.base,
                VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE,
            );
        }
        // Properties.
        if JSReceiver::has_fast_properties(object.arrow() as *const JSReceiver) {
            let properties = JSReceiver::property_array(object.arrow() as *const JSReceiver);
            if properties.base.base.ne(ReadOnlyRoots::from_heap((*this).heap).empty_property_array().base.base.base) {
                let over_allocated =
                    Map::unused_property_fields(HeapObject::map(object.arrow() as *const HeapObject).arrow())
                        .wrapping_mul(TAGGED_SIZE) as usize;
                Self::record_virtual_object_stats(
                    this,
                    object.base,
                    properties.base,
                    if Map::is_prototype_map(HeapObject::map(object.arrow() as *const HeapObject).arrow()) {
                        VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE
                    } else {
                        VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE
                    },
                    HeapObject::size(properties.arrow() as *const HeapObject) as usize,
                    over_allocated,
                    CowMode::CheckCow,
                );
            }
        } else {
            let properties = JSReceiver::property_dictionary(object.arrow() as *const JSReceiver);
            Self::record_hash_table_virtual_object_stats::<
                NameDictionary,
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            >(
                this,
                object.base,
                properties,
                if Map::is_prototype_map(HeapObject::map(object.arrow() as *const HeapObject).arrow()) {
                    VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE
                } else {
                    VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE
                },
            );
        }
        // Elements.
        let elements = JSObject::elements(object.arrow());
        if JSObject::has_dictionary_elements(object.arrow()) {
            Self::record_hash_table_virtual_object_stats::<
                NumberDictionary,
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            >(
                this,
                object.base,
                cast::<Tagged<FixedArrayBase>, Tagged<NumberDictionary>, NumberDictionary, FixedArrayBase>(elements),
                if is_js_array_heap_object(object.base) {
                    VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE
                } else {
                    VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE
                },
            );
        } else if is_js_array_heap_object(object.base) {
            if elements.base.base.ne(ReadOnlyRoots::from_heap((*this).heap).empty_fixed_array().base.base.base) {
                let elements_object_size = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut HeapObject::safe_size(
                    elements.arrow() as *const HeapObject,
                ));
                let elements_len =
                    *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(elements.arrow()));
                let element_size =
                    rt::div(elements_object_size.wrapping_sub(FixedArrayBase::HEADER_SIZE), elements_len) as usize;
                let length: u32 = rt::f64_to_u32(Object::number_value(JSArray::length(
                    cast::<Tagged<JSObject>, Tagged<JSArray>, JSArray, JSObject>(object).arrow(),
                )));
                let over_allocated = elements_len.wrapping_sub(length) as usize * element_size;
                Self::record_virtual_object_stats(
                    this,
                    object.base,
                    elements.base,
                    VirtualInstanceType::ARRAY_ELEMENTS_TYPE,
                    HeapObject::size(elements.arrow() as *const HeapObject) as usize,
                    over_allocated,
                    CowMode::CheckCow,
                );
            }
        } else {
            Self::record_simple_virtual_object_stats(
                this,
                object.base,
                elements.base,
                VirtualInstanceType::OBJECT_ELEMENTS_TYPE,
            );
        }
        // JSCollections.
        if is_js_collection(object.base) {
            let maybe_table = JSCollection::table(
                cast::<Tagged<JSObject>, Tagged<JSCollection>, JSCollection, JSObject>(object).arrow(),
            );
            if !is_undefined_object(maybe_table) {
                // TODO(bmeurer): Properly compute over-allocation here.
                Self::record_simple_virtual_object_stats(
                    this,
                    object.base,
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(maybe_table),
                    VirtualInstanceType::JS_COLLECTION_TABLE_TYPE,
                );
            }
        }
    }
}

pub unsafe fn get_feedback_slot_type(
    maybe_obj: TaggedMaybeObject,
    kind: FeedbackSlotKind,
    isolate: *mut Isolate,
) -> VirtualInstanceType {
    if maybe_obj.base.is_cleared() {
        return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE;
    }
    let obj = maybe_obj.base.get_heap_object_or_smi();
    match kind {
        FeedbackSlotKind::Call => {
            if obj.base.eq(FactoryBase::<Factory>::uninitialized_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .deref()
            .base
            .base)
            {
                return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE;
            }
            VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE
        }
        FeedbackSlotKind::LoadProperty
        | FeedbackSlotKind::LoadGlobalInsideTypeof
        | FeedbackSlotKind::LoadGlobalNotInsideTypeof
        | FeedbackSlotKind::LoadKeyed
        | FeedbackSlotKind::HasKeyed => {
            if obj.base.eq(FactoryBase::<Factory>::uninitialized_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .deref()
            .base
            .base)
            {
                return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE;
            }
            VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_TYPE
        }
        FeedbackSlotKind::SetNamedSloppy
        | FeedbackSlotKind::SetNamedStrict
        | FeedbackSlotKind::DefineNamedOwn
        | FeedbackSlotKind::StoreGlobalSloppy
        | FeedbackSlotKind::StoreGlobalStrict
        | FeedbackSlotKind::SetKeyedSloppy
        | FeedbackSlotKind::SetKeyedStrict => {
            if obj.base.eq(FactoryBase::<Factory>::uninitialized_symbol::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .deref()
            .base
            .base)
            {
                return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE;
            }
            VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE
        }
        FeedbackSlotKind::BinaryOp | FeedbackSlotKind::CompareOp => VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE,
        _ => VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
    }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn record_virtual_feedback_vector_details(this: *mut Self, vector: Tagged<FeedbackVector>) {
        if ne_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            UnorderedSetKeyEqualSafe::find(&raw mut (*this).virtual_objects, &raw const vector.base),
            UnorderedSetKeyEqualSafe::end(&raw mut (*this).virtual_objects),
        ) {
            return;
        }
        // Manually insert the feedback vector into the virtual object list, since
        // we're logging its component parts separately.
        UnorderedSetKeyEqualSafe::insert_x(&raw mut (*this).virtual_objects, &raw const vector.base);
        let mut calculated_size: usize = 0;
        // Log the feedback vector's header (fixed fields).
        let header_size =
            FeedbackVector::slots_start(vector.arrow()).base.address().wrapping_sub(vector.base.address());
        ObjectStats::record_virtual_object_stats(
            (*this).stats,
            vector.base,
            VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE,
            header_size,
            ObjectStats::NO_OVER_ALLOCATION,
        );
        calculated_size = calculated_size.wrapping_add(header_size);
        // Iterate over the feedback slots and log each one.
        if !SharedFunctionInfo::has_feedback_metadata(FeedbackVector::shared_function_info(vector.arrow()).arrow()) {
            return;
        }
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut it = FeedbackMetadataIterator::new_tagged(FeedbackVector::metadata(vector.arrow()), no_gc);
        while FeedbackMetadataIterator::has_next(&raw const it) {
            let slot = FeedbackMetadataIterator::next(&raw mut it);
            // Log the entry (or entries) taken up by this slot.
            let slot_size = FeedbackMetadataIterator::entry_size(&raw const it).wrapping_mul(TAGGED_SIZE) as usize;
            ObjectStats::record_virtual_object_stats(
                (*this).stats,
                vector.base,
                get_feedback_slot_type(
                    FeedbackVector::get(vector.arrow(), slot),
                    FeedbackMetadataIterator::kind(&raw const it),
                    Heap::isolate((*this).heap),
                ),
                slot_size,
                ObjectStats::NO_OVER_ALLOCATION,
            );
            calculated_size = calculated_size.wrapping_add(slot_size);
            // Log the monomorphic/polymorphic helper objects that this slot owns.
            let mut i: i32 = 0;
            while i < FeedbackMetadataIterator::entry_size(&raw const it) {
                let raw_object = FeedbackVector::get(vector.arrow(), slot.with_offset(i));
                let mut object = TaggedHeapObject::new();
                if raw_object.base.get_heap_object_with_result(&raw mut object) {
                    if is_cell_heap_object(object) || is_weak_fixed_array_heap_object(object) {
                        Self::record_simple_virtual_object_stats(
                            this,
                            vector.base,
                            object,
                            VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE,
                        );
                    }
                }
                i += 1;
            }
        }
        let _cmp = cmp_eq_impl_13::<usize, i32>(calculated_size, HeapObject::size(vector.arrow() as *const HeapObject));
        rt::check!(_cmp, v8_fatal, c"calculated_size == vector->Size()");
    }

    pub unsafe fn record_virtual_fixed_array_details(this: *mut Self, array: Tagged<FixedArray>) {
        if Self::is_cow_array(this, <Tagged<FixedArrayBase>>::from_tagged::<FixedArray>(array)) {
            Self::record_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                array.base,
                VirtualInstanceType::COW_ARRAY_TYPE,
                HeapObject::size(array.arrow() as *const HeapObject) as usize,
                ObjectStats::NO_OVER_ALLOCATION,
                CowMode::IgnoreCow,
            );
        }
    }

    pub unsafe fn collect_statistics(
        this: *mut Self,
        obj: TaggedHeapObject,
        phase: ObjectStatsCollectorImplPhase,
        collect_field_stats: CollectFieldStats,
    ) {
        let map = HeapObject::map(obj.arrow());
        let instance_type = Map::instance_type(map.arrow());
        rt::check!(
            !is_trusted_object(instance_type) || outside_sandbox_or_in_readonly_space(obj),
            v8_fatal,
            c"InstanceTypeChecker::IsTrustedObject(instance_type) implies OutsideSandboxOrInReadonlySpace(obj)"
        );
        match phase {
            ObjectStatsCollectorImplPhase::Phase0 => {
                if is_allocation_site(instance_type) {
                    Self::record_virtual_allocation_site_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<AllocationSite>, AllocationSite, HeapObject>(obj),
                    );
                }
            }
            ObjectStatsCollectorImplPhase::Phase1 => {
                if is_feedback_vector(instance_type) {
                    Self::record_virtual_feedback_vector_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<FeedbackVector>, FeedbackVector, HeapObject>(obj),
                    );
                } else if is_map(instance_type) {
                    Self::record_virtual_map_details(this, cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj));
                } else if is_bytecode_array(instance_type) {
                    Self::record_virtual_bytecode_array_details(
                        this,
                        trusted_cast::<TaggedHeapObject, Tagged<BytecodeArray>, BytecodeArray, HeapObject>(obj),
                    );
                } else if is_instruction_stream(instance_type) {
                    Self::record_virtual_code_details(
                        this,
                        trusted_cast::<TaggedHeapObject, Tagged<InstructionStream>, InstructionStream, HeapObject>(obj),
                    );
                } else if is_function_template_info(instance_type) {
                    Self::record_virtual_function_template_info_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(obj),
                    );
                } else if is_js_global_object(instance_type) {
                    Self::record_virtual_js_global_object_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<JSGlobalObject>, JSGlobalObject, HeapObject>(obj),
                    );
                } else if is_js_object(instance_type) {
                    // This phase needs to come after record_virtual_allocation_site_details
                    // to properly split among boilerplates.
                    Self::record_virtual_js_object_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<JSObject>, JSObject, HeapObject>(obj),
                    );
                } else if is_shared_function_info(instance_type) {
                    Self::record_virtual_shared_function_info_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(obj),
                    );
                } else if is_context(instance_type) {
                    Self::record_virtual_context(
                        this,
                        cast::<TaggedHeapObject, Tagged<Context>, Context, HeapObject>(obj),
                    );
                } else if is_script(instance_type) {
                    Self::record_virtual_script_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(obj),
                    );
                } else if is_array_boilerplate_description(instance_type) {
                    Self::record_virtual_array_boilerplate_description(
                        this,
                        cast::<
                            TaggedHeapObject,
                            Tagged<ArrayBoilerplateDescription>,
                            ArrayBoilerplateDescription,
                            HeapObject,
                        >(obj),
                    );
                } else if is_fixed_array_exact(instance_type) {
                    // Has to go last as it triggers too eagerly.
                    Self::record_virtual_fixed_array_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj),
                    );
                }
            }
            ObjectStatsCollectorImplPhase::Phase2 => {
                let mut over_allocated = ObjectStats::NO_OVER_ALLOCATION;
                if is_external_string(instance_type) {
                    // This has to be in Phase2 to avoid conflicting with recording Script
                    // sources. We still want to run record_object_stats after though.
                    Self::record_virtual_external_string_details(
                        this,
                        cast::<TaggedHeapObject, Tagged<ExternalString>, ExternalString, HeapObject>(obj),
                    );
                } else if is_js_object(instance_type) {
                    over_allocated =
                        Map::instance_size(map.arrow()).wrapping_sub(Map::used_instance_size(map.arrow())) as usize;
                }
                let recorded = Self::record_object_stats(
                    this,
                    obj,
                    instance_type,
                    HeapObject::size(obj.arrow()) as usize,
                    over_allocated,
                );
                if recorded && is_descriptor_array(instance_type) {
                    // This DescriptorArray has just been recorded, append stats about
                    // potentially wasted memory in the object.
                    Self::record_potential_descriptor_array_savings_stats(
                        this,
                        cast::<TaggedHeapObject, Tagged<DescriptorArray>, DescriptorArray, HeapObject>(obj),
                    );
                }
                if matches!(collect_field_stats, CollectFieldStats::Yes) {
                    FieldStatsCollector::record_stats(&raw mut (*this).field_stats_collector, obj);
                }
            }
        }
    }

    pub unsafe fn collect_global_statistics(this: *mut Self) {
        // FixedArray.
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::serialized_objects((*this).heap),
            VirtualInstanceType::SERIALIZED_OBJECTS_TYPE,
        );
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::smi_string_cache((*this).heap).base,
            VirtualInstanceType::NUMBER_STRING_CACHE_TYPE,
        );
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::double_string_cache((*this).heap).base,
            VirtualInstanceType::NUMBER_STRING_CACHE_TYPE,
        );
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::string_split_cache((*this).heap).base,
            VirtualInstanceType::STRING_SPLIT_CACHE_TYPE,
        );
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::regexp_split_cache((*this).heap).base,
            VirtualInstanceType::STRING_SPLIT_CACHE_TYPE,
        );
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            Heap::regexp_multiple_cache((*this).heap).base,
            VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE,
        );
        // WeakArrayList.
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            cast::<Tagged<WeakArrayList>, Tagged<WeakArrayList>, WeakArrayList, WeakArrayList>(Heap::script_list(
                (*this).heap,
            ))
            .base,
            VirtualInstanceType::SCRIPT_LIST_TYPE,
        );
    }

    pub unsafe fn record_object_stats(
        this: *mut Self,
        obj: TaggedHeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) -> bool {
        if eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            UnorderedSetKeyEqualSafe::find(&raw mut (*this).virtual_objects, &raw const obj),
            UnorderedSetKeyEqualSafe::end(&raw mut (*this).virtual_objects),
        ) {
            ObjectStats::record_object_stats((*this).stats, obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn can_record_fixed_array(this: *mut Self, array: Tagged<FixedArrayBase>) -> bool {
        let roots = ReadOnlyRoots::from_heap((*this).heap);
        array.base.base.ne(roots.empty_fixed_array().base.base.base)
            && array.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
            && array.base.base.ne(roots.empty_property_dictionary().base.base.base)
    }

    pub unsafe fn is_cow_array(this: *mut Self, array: Tagged<FixedArrayBase>) -> bool {
        HeapObject::map(array.arrow() as *const HeapObject).base.base.eq(ReadOnlyRoots::from_heap((*this).heap)
            .fixed_cow_array_map()
            .base
            .base
            .base)
    }

    pub unsafe fn same_liveness(this: *mut Self, obj1: TaggedHeapObject, obj2: TaggedHeapObject) -> bool {
        if obj1.is_null() || obj2.is_null() {
            return true;
        }
        let obj1_marked =
            MarkingHelper::is_marked_or_always_live_non_atomic_marking_state((*this).heap, (*this).marking_state, obj1);
        let obj2_marked =
            MarkingHelper::is_marked_or_always_live_non_atomic_marking_state((*this).heap, (*this).marking_state, obj2);
        obj1_marked == obj2_marked
    }

    pub unsafe fn record_virtual_map_details(this: *mut Self, map: Tagged<Map>) {
        // TODO(mlippautz): map->dependent_code(): DEPENDENT_CODE_TYPE.

        // For Map we want to distinguish between various different states
        // to get a better picture of what's going on in MapSpace. This
        // method computes the virtual instance type to use for a given map,
        // using MAP_TYPE for regular maps that aren't special in any way.
        if Map::is_prototype_map(map.arrow()) {
            if Map::is_dictionary_map(map.arrow()) {
                Self::record_simple_virtual_object_stats(
                    this,
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE,
                );
            } else if Map::is_abandoned_prototype_map(map.arrow()) {
                Self::record_simple_virtual_object_stats(
                    this,
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE,
                );
            } else {
                Self::record_simple_virtual_object_stats(
                    this,
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_PROTOTYPE_TYPE,
                );
            }
        } else if Map::is_deprecated(map.arrow()) {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_DEPRECATED_TYPE,
            );
        } else if Map::is_dictionary_map(map.arrow()) {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_DICTIONARY_TYPE,
            );
        } else if Map::is_stable(map.arrow()) {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_STABLE_TYPE,
            );
        } else {
            // This will be logged as MAP_TYPE in Phase2.
        }
        // V8_ENABLE_WEBASSEMBLY
        let mut array = <Tagged<DescriptorArray>>::new();
        if Map::owns_descriptors(map.arrow()) && !is_any_wasm_object_map(map) && {
            array = Map::instance_descriptors(map.arrow());
            array.base.base.ne(ReadOnlyRoots::from_heap((*this).heap).empty_descriptor_array().base.base.base)
        } {
            // Generally DescriptorArrays have their own instance type already
            // (DESCRIPTOR_ARRAY_TYPE), but we'd like to be able to tell which
            // of those are for (abandoned) prototypes, and which of those are
            // owned by deprecated maps.
            let mut recorded = false;
            if Map::is_prototype_map(map.arrow()) {
                recorded = Self::record_simple_virtual_object_stats(
                    this,
                    map.base,
                    array.base,
                    VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
                );
            } else if Map::is_deprecated(map.arrow()) {
                recorded = Self::record_simple_virtual_object_stats(
                    this,
                    map.base,
                    array.base,
                    VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
                );
            }
            if recorded {
                // This DescriptorArray has just been recorded, append stats about
                // potentially wasted memory in the object.
                Self::record_potential_descriptor_array_savings_stats(this, array);
            }
            let enum_cache = DescriptorArray::enum_cache(array.arrow());
            Self::record_simple_virtual_object_stats(
                this,
                array.base,
                EnumCache::keys(enum_cache.arrow()).base,
                VirtualInstanceType::ENUM_KEYS_CACHE_TYPE,
            );
            Self::record_simple_virtual_object_stats(
                this,
                array.base,
                EnumCache::indices(enum_cache.arrow()).base,
                VirtualInstanceType::ENUM_INDICES_CACHE_TYPE,
            );
        }
        if Map::is_prototype_map(map.arrow()) {
            let mut prototype_info = <Tagged<PrototypeInfo>>::new();
            if Map::try_get_prototype_info(map.arrow(), &raw mut prototype_info) {
                let users = PrototypeInfo::prototype_users(prototype_info.arrow()).base;
                if is_weak_fixed_array(users) {
                    Self::record_simple_virtual_object_stats(
                        this,
                        map.base,
                        cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(users).base,
                        VirtualInstanceType::PROTOTYPE_USERS_TYPE,
                    );
                }
            }
        }
    }

    pub unsafe fn record_virtual_script_details(this: *mut Self, script: Tagged<Script>) {
        Self::record_simple_virtual_object_stats(
            this,
            script.base,
            Script::infos(script.arrow()).base,
            VirtualInstanceType::SCRIPT_INFOS_TYPE,
        );
        // Log the size of external source code.
        let raw_source = TaggedObject::from_tagged_impl(Script::source(script.arrow()).base.base);
        if heap_object::is_external_string(raw_source) {
            // The contents of external strings aren't on the heap, so we have to record
            // them manually. The on-heap String object is recorded independently in
            // the normal pass.
            let string = cast::<TaggedObject, Tagged<ExternalString>, ExternalString, Object>(raw_source);
            let resource = ExternalString::resource(string.arrow(), Self::isolate(this)) as usize;
            let off_heap_size = ExternalString::external_payload_size(string.arrow()) as usize;
            Self::record_external_resource_stats(
                this,
                resource,
                if String::is_one_byte_representation(string.arrow() as *const String) {
                    VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE
                },
                off_heap_size,
            );
        } else if is_string(raw_source) {
            let source = cast::<TaggedObject, Tagged<String>, String, Object>(raw_source);
            Self::record_simple_virtual_object_stats(
                this,
                script.base,
                source.base,
                if String::is_one_byte_representation(source.arrow()) {
                    VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE
                },
            );
        }
    }

    pub unsafe fn record_virtual_external_string_details(this: *mut Self, string: Tagged<ExternalString>) {
        // Track the external string resource size in a separate category.

        let resource = ExternalString::resource(string.arrow(), Self::isolate(this)) as usize;
        let off_heap_size = ExternalString::external_payload_size(string.arrow()) as usize;
        Self::record_external_resource_stats(
            this,
            resource,
            if String::is_one_byte_representation(string.arrow() as *const String) {
                VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE
            } else {
                VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE
            },
            off_heap_size,
        );
    }

    pub unsafe fn record_virtual_shared_function_info_details(this: *mut Self, info: Tagged<SharedFunctionInfo>) {
        // Uncompiled SharedFunctionInfo gets its own category.
        if !SharedFunctionInfo::is_compiled(info.arrow()) {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                info.base,
                VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
            );
        }
    }

    pub unsafe fn record_virtual_array_boilerplate_description(
        this: *mut Self,
        description: Tagged<ArrayBoilerplateDescription>,
    ) {
        Self::record_virtual_objects_for_constant_pool_or_embedded_objects(
            this,
            description.base,
            ArrayBoilerplateDescription::constant_elements(description.arrow()).base,
            VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
        );
    }

    /// Specific recursion into constant pool or embedded code objects. Records
    /// FixedArrays and Tuple2.
    pub unsafe fn record_virtual_objects_for_constant_pool_or_embedded_objects(
        this: *mut Self,
        parent: TaggedHeapObject,
        object: TaggedHeapObject,
        type_: VirtualInstanceType,
    ) {
        if is_inaccessible(object) {
            return;
        }
        if !Self::record_simple_virtual_object_stats(this, parent, object, type_) {
            return;
        }
        if is_fixed_array_exact_heap_object(object) {
            let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(object);
            let array_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                array.arrow() as *const FixedArrayBase,
            ));
            for i in 0..array_len {
                let entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                if !is_heap_object(entry) {
                    continue;
                }
                Self::record_virtual_objects_for_constant_pool_or_embedded_objects(
                    this,
                    array.base,
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(entry),
                    type_,
                );
            }
        }
    }

    pub unsafe fn record_virtual_bytecode_array_details(this: *mut Self, bytecode: Tagged<BytecodeArray>) {
        Self::record_simple_virtual_object_stats(
            this,
            bytecode.base,
            BytecodeArray::constant_pool(bytecode.arrow()).base,
            VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
        );
        // FixedArrays on constant pool are used for holding descriptor information.
        // They are shared with optimized code.
        let constant_pool = BytecodeArray::constant_pool(bytecode.arrow());
        let constant_pool_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
            constant_pool.arrow() as *const TrustedFixedArrayBase,
        ));
        for i in 0..constant_pool_len {
            let entry = TaggedArrayBaseTrustedFixedArray::get(
                constant_pool.arrow() as *const TaggedArrayBaseTrustedFixedArray,
                i,
            );
            if heap_object::is_fixed_array_exact(entry) {
                Self::record_virtual_objects_for_constant_pool_or_embedded_objects(
                    this,
                    constant_pool.base,
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(entry),
                    VirtualInstanceType::EMBEDDED_OBJECT_TYPE,
                );
            }
        }
        Self::record_simple_virtual_object_stats(
            this,
            bytecode.base,
            BytecodeArray::handler_table(bytecode.arrow()).base,
            VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
        );
        if BytecodeArray::has_source_position_table(bytecode.arrow()) {
            Self::record_simple_virtual_object_stats(
                this,
                bytecode.base,
                BytecodeArray::source_position_table(bytecode.arrow()).base,
                VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE,
            );
        }
    }
}

pub unsafe fn code_kind_to_virtual_instance_type(kind: CodeKind) -> VirtualInstanceType {
    match kind {
        CodeKind::BYTECODE_HANDLER => VirtualInstanceType::BYTECODE_HANDLER,
        CodeKind::FOR_TESTING => VirtualInstanceType::FOR_TESTING,
        CodeKind::FOR_TESTING_JS => VirtualInstanceType::FOR_TESTING_JS,
        CodeKind::BUILTIN => VirtualInstanceType::BUILTIN,
        CodeKind::REGEXP => VirtualInstanceType::REGEXP,
        CodeKind::WASM_FUNCTION => VirtualInstanceType::WASM_FUNCTION,
        CodeKind::WASM_TO_CAPI_FUNCTION => VirtualInstanceType::WASM_TO_CAPI_FUNCTION,
        CodeKind::WASM_TO_JS_FUNCTION => VirtualInstanceType::WASM_TO_JS_FUNCTION,
        CodeKind::JS_TO_WASM_FUNCTION => VirtualInstanceType::JS_TO_WASM_FUNCTION,
        CodeKind::C_WASM_ENTRY => VirtualInstanceType::C_WASM_ENTRY,
        CodeKind::INTERPRETED_FUNCTION => VirtualInstanceType::INTERPRETED_FUNCTION,
        CodeKind::BASELINE => VirtualInstanceType::BASELINE,
        CodeKind::MAGLEV => VirtualInstanceType::MAGLEV,
        CodeKind::TURBOFAN_JS => VirtualInstanceType::TURBOFAN_JS,
        CodeKind::WASM_STACK_ENTRY => VirtualInstanceType::WASM_STACK_ENTRY,
    }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn record_virtual_code_details(this: *mut Self, istream: Tagged<InstructionStream>) {
        let mut code = <Tagged<Code>>::new();
        if !InstructionStream::try_get_code(istream.arrow(), &raw mut code, ACQUIRE_LOAD) {
            return;
        }
        Self::record_simple_virtual_object_stats(
            this,
            TaggedHeapObject::new(),
            istream.base,
            code_kind_to_virtual_instance_type(Code::kind(code.arrow())),
        );
        Self::record_simple_virtual_object_stats(
            this,
            istream.base,
            InstructionStream::relocation_info(istream.arrow()).base,
            VirtualInstanceType::RELOC_INFO_TYPE,
        );
        if code_kind_is_optimized_js_function(Code::kind(code.arrow())) {
            let source_position_table =
                TaggedObject::from_tagged_impl(Code::source_position_table(code.arrow()).base.base);
            if is_heap_object(source_position_table) {
                Self::record_simple_virtual_object_stats(
                    this,
                    istream.base,
                    cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(source_position_table),
                    VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE,
                );
            }
            Self::record_simple_virtual_object_stats(
                this,
                istream.base,
                Code::deoptimization_data(code.arrow()).base,
                VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE,
            );
            let input_data = Code::deoptimization_data(code.arrow());
            if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                input_data.arrow() as *const TrustedFixedArrayBase
            )) > 0
            {
                Self::record_simple_virtual_object_stats(
                    this,
                    Code::deoptimization_data(code.arrow()).base,
                    DeoptimizationData::literal_array(input_data.arrow()).base,
                    VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE,
                );
            }
        }
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        {
            rt::local!(it = RelocIterator::construct_with_code(code, mode_mask));
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                'next: {
                    let target = RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                        it as *mut RelocIteratorBase<RelocInfo>,
                    ));
                    if is_inaccessible(target) {
                        break 'next;
                    }
                    if is_fixed_array_exact_heap_object(target) {
                        Self::record_virtual_objects_for_constant_pool_or_embedded_objects(
                            this,
                            istream.base,
                            cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(target),
                            VirtualInstanceType::EMBEDDED_OBJECT_TYPE,
                        );
                    }
                }
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }

    pub unsafe fn record_virtual_context(this: *mut Self, context: Tagged<Context>) {
        if is_native_context_heap_object(context.base) {
            Self::record_object_stats(
                this,
                context.base,
                instance_types::NATIVE_CONTEXT_TYPE,
                HeapObject::size(context.arrow() as *const HeapObject) as usize,
                ObjectStats::NO_OVER_ALLOCATION,
            );
            if is_weak_array_list(Context::retained_maps(context.arrow())) {
                Self::record_simple_virtual_object_stats(
                    this,
                    context.base,
                    cast::<TaggedObject, Tagged<WeakArrayList>, WeakArrayList, Object>(Context::retained_maps(
                        context.arrow(),
                    ))
                    .base,
                    VirtualInstanceType::RETAINED_MAPS_TYPE,
                );
            }
        } else if Context::is_function_context(context.arrow()) {
            Self::record_object_stats(
                this,
                context.base,
                instance_types::FUNCTION_CONTEXT_TYPE,
                HeapObject::size(context.arrow() as *const HeapObject) as usize,
                ObjectStats::NO_OVER_ALLOCATION,
            );
        } else {
            Self::record_simple_virtual_object_stats(
                this,
                TaggedHeapObject::new(),
                context.base,
                VirtualInstanceType::OTHER_CONTEXT_TYPE,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsVisitor {
    pub live_collector: *mut ObjectStatsCollectorImpl,
    pub dead_collector: *mut ObjectStatsCollectorImpl,
    pub heap: *mut Heap,
    pub marking_state: *mut NonAtomicMarkingState,
    pub phase: ObjectStatsCollectorImplPhase,
}

impl ObjectStatsVisitor {
    #[inline]
    pub unsafe fn new(
        heap: *mut Heap,
        live_collector: *mut ObjectStatsCollectorImpl,
        dead_collector: *mut ObjectStatsCollectorImpl,
        phase: ObjectStatsCollectorImplPhase,
    ) -> Self {
        Self { live_collector, dead_collector, heap, marking_state: Heap::non_atomic_marking_state(heap), phase }
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, obj: TaggedHeapObject) {
        if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state((*this).heap, (*this).marking_state, obj) {
            ObjectStatsCollectorImpl::collect_statistics(
                (*this).live_collector,
                obj,
                (*this).phase,
                CollectFieldStats::Yes,
            );
        } else {
            ObjectStatsCollectorImpl::collect_statistics(
                (*this).dead_collector,
                obj,
                (*this).phase,
                CollectFieldStats::No,
            );
        }
    }
}

pub unsafe fn iterate_heap(heap: *mut Heap, visitor: *mut ObjectStatsVisitor) {
    // We don't perform a GC while collecting object stats but need this scope for
    // the nested SafepointScope inside CombinedHeapObjectIterator.
    rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    let mut obj = CombinedHeapObjectIterator::next(iterator);
    while !obj.is_null() {
        'next: {
            if is_inaccessible(obj) {
                break 'next;
            }
            ObjectStatsVisitor::visit(visitor, obj);
        }
        obj = CombinedHeapObjectIterator::next(iterator);
    }
}

impl ObjectStatsCollector {
    /// Collects type information of live and dead objects. Requires mark bits to
    /// be present.
    pub unsafe fn collect(this: *mut Self) {
        rt::object!(live_collector = ObjectStatsCollectorImpl::construct((*this).heap, (*this).live));
        rt::object!(dead_collector = ObjectStatsCollectorImpl::construct((*this).heap, (*this).dead));
        ObjectStatsCollectorImpl::collect_global_statistics(live_collector);
        for i in 0..ObjectStatsCollectorImpl::NUMBER_OF_PHASES {
            let mut visitor = ObjectStatsVisitor::new(
                (*this).heap,
                live_collector,
                dead_collector,
                ObjectStatsCollectorImplPhase::phase(i as u32),
            );
            iterate_heap((*this).heap, &raw mut visitor);
        }
    }
}
