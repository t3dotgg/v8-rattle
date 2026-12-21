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

use std::ptr;
use crate::instance_types;
use crate::lib::algorithm::{__unwrap_iter_impl, sort_with_comp_2};
use crate::lib::hash_table::{eq_hash_const_iterator, ne_hash_const_iterator};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::unordered_map::{UnorderedMapJSObjectFieldStats, eq};
use crate::lib::unordered_set::{UnorderedSetKeyEqualSafe, UnorderedSetUsize};
use crate::lib::utility::make_pair;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check_eq_3, check_lt, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::strong_alias::{GCEpoch, print_gc_epoch};
use crate::src::base::vector::Vector;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, DOUBLE_SIZE, EMBEDDER_DATA_SLOT_SIZE, HeapObjectReferenceType, SIZET_SIZE, SYSTEM_POINTER_SIZE,
    TAGGED_SIZE, TrustedPointerMode,
};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, TrustedSpaceCompressionScheme, V8HeapCompressionScheme};
use crate::src::copies::base::bits::count_leading_zeros_usize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::combined_heap::CombinedHeapObjectIterator;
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
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot};
use crate::src::objects::contexts::Context;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{
    GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape, NumberDictionary,
    NumberDictionaryShape,
};
use crate::src::objects::feedback_vector::{FeedbackMetadataIterator, FeedbackSlotKind, FeedbackVector};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::is_any;
use crate::src::objects::fixed_array::{FixedArray, WeakArrayList};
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
use crate::src::objects::internal_index::InternalIndexRange;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_collection::JSCollection;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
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
use crate::src::objects::slots::{ExternalPointerSlot, TrustedPointerSlot};
use crate::src::objects::string::{ExternalString, SeqString, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{MaybeObject, Union};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitorWithCageBases};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::{print_collection, print_usize};
use crate::src::utils::utils::printf;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_fixed_array};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStats {
    pub heap: Ptr<Heap>,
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
    pub objects_main: vector<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>,
    pub objects_trusted: vector<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>,
    pub objects_code: vector<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>,
}

impl ObjectStats {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.objects_code.destroy();
        self.objects_trusted.destroy();
        self.objects_main.destroy();
    }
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
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.m().objects_main = vector::<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>::new();
        self.m().objects_trusted = vector::<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>::new();
        self.m().objects_code = vector::<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>::new();
        self.clear_object_stats(true);
    }

    /// ObjectStats are kept in two arrays, counts and sizes. Related stats are
    /// stored in a contiguous linear buffer. Stats groups are stored one after
    /// another.
    pub const FIRST_VIRTUAL_TYPE: i32 = instance_types::LAST_TYPE as i32 + 1;

    pub const OBJECT_STATS_COUNT: i32 = Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::LAST_VIRTUAL_TYPE as i32 + 1;

    #[inline]
    pub unsafe fn object_count_last_gc(&self, index: usize) -> usize {
        *self.object_counts_last_time.p().cast::<usize>().add(index)
    }

    #[inline]
    pub unsafe fn object_size_last_gc(&self, index: usize) -> usize {
        *self.object_sizes_last_time.p().cast::<usize>().add(index)
    }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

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
    pub heap: Ptr<Heap>,
    pub live: Ptr<ObjectStats>,
    pub dead: Ptr<ObjectStats>,
}

impl ObjectStatsCollector {
    #[inline]
    // DCHECK_NOT_NULL(heap);
    // DCHECK_NOT_NULL(live);
    // DCHECK_NOT_NULL(dead);
    pub unsafe fn new(heap: Ptr<Heap>, live: Ptr<ObjectStats>, dead: Ptr<ObjectStats>) -> Self {
        Self { heap, live, dead }
    }
}

pub static OBJECT_STATS_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldStatsCollector {
    pub base: ObjectVisitorWithCageBases,
    pub field_stats_cache: UnorderedMapJSObjectFieldStats,
    pub heap: Ptr<Heap>,
    pub tagged_fields_count: Ptr<usize>,
    pub embedder_fields_count: Ptr<usize>,
    pub inobject_smi_fields_count: Ptr<usize>,
    pub boxed_double_fields_count: Ptr<usize>,
    pub string_data_count: Ptr<usize>,
    pub raw_fields_count: Ptr<usize>,
}

rt::derives!(FieldStatsCollector, base: ObjectVisitorWithCageBases);

impl FieldStatsCollector {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FIELD_STATS_COLLECTOR_VTABLE));
        self.field_stats_cache.destroy_2();
        ObjectVisitorWithCageBases::destroy(self);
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
    pub unsafe fn set_embedded_fields_count(&self, value: u32) {
        rt::bits_set_wide((&raw const self.bits).cast_mut().cast(), 0, 10, value as u64)
    }

    #[inline(always)]
    pub unsafe fn smi_fields_count(&self) -> u32 { rt::bits_get_wide((&raw const self.bits).cast(), 10, 10) as u32 }

    #[inline(always)]
    pub unsafe fn set_smi_fields_count(&self, value: u32) {
        rt::bits_set_wide((&raw const self.bits).cast_mut().cast(), 10, 10, value as u64)
    }
}

impl JSObjectFieldStats {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: [0; 3] } }
}

impl FieldStatsCollector {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        tagged_fields_count: Ptr<usize>,
        embedder_fields_count: Ptr<usize>,
        inobject_smi_fields_count: Ptr<usize>,
        boxed_double_fields_count: Ptr<usize>,
        string_data_count: Ptr<usize>,
        raw_fields_count: Ptr<usize>,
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
        this.vptr = Ptr::new(rt::table!(FIELD_STATS_COLLECTOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn record_stats(&self, host: TaggedHeapObject) {
        let old_pointer_fields_count = *self.tagged_fields_count;
        visit_object(self.heap.isolate(), host, self.p().cast());
        let mut tagged_fields_count_in_object = (*self.tagged_fields_count).wrapping_sub(old_pointer_fields_count);
        let object_size_in_words = host.size() / TAGGED_SIZE;
        rt::dcheck!(tagged_fields_count_in_object as i128 <= object_size_in_words as i128);
        let mut raw_fields_count_in_object =
            (object_size_in_words as usize).wrapping_sub(tagged_fields_count_in_object);
        if is_js_object_heap_object(host) {
            let field_stats = self.get_inobject_field_stats(host.map());
            // Embedder fields are already included into pointer words.
            rt::dcheck!(field_stats.embedded_fields_count() as usize <= tagged_fields_count_in_object);
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.embedded_fields_count() as usize);
            *self.tagged_fields_count.m() =
                (*self.tagged_fields_count).wrapping_sub(field_stats.embedded_fields_count() as usize);
            *self.embedder_fields_count.m() =
                (*self.embedder_fields_count).wrapping_add(field_stats.embedded_fields_count() as usize);
            // Smi fields are also included into pointer words.
            tagged_fields_count_in_object =
                tagged_fields_count_in_object.wrapping_sub(field_stats.smi_fields_count() as usize);
            *self.tagged_fields_count.m() =
                (*self.tagged_fields_count).wrapping_sub(field_stats.smi_fields_count() as usize);
            *self.inobject_smi_fields_count.m() =
                (*self.inobject_smi_fields_count).wrapping_add(field_stats.smi_fields_count() as usize);
        } else if is_heap_number_heap_object(host) {
            rt::dcheck!((DOUBLE_SIZE / TAGGED_SIZE) as usize <= raw_fields_count_in_object);
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub((DOUBLE_SIZE / TAGGED_SIZE) as usize);
            *self.boxed_double_fields_count.m() = (*self.boxed_double_fields_count).wrapping_add(1);
        } else if is_seq_string_heap_object(host) {
            let string_data = (cast::<SeqString, HeapObject, _, Tagged<SeqString>>(host)
                .length_with_acquire_load_tag(ACQUIRE_LOAD)
                .wrapping_mul(if cast::<String, HeapObject, _, Tagged<String>>(host).is_one_byte_representation() {
                    1i32
                } else {
                    2i32
                } as u32)
                / TAGGED_SIZE as u32) as i32;
            rt::dcheck!(string_data as i128 <= raw_fields_count_in_object as i128);
            raw_fields_count_in_object = raw_fields_count_in_object.wrapping_sub(string_data as usize);
            *self.string_data_count.m() = (*self.string_data_count).wrapping_add(string_data as usize);
        }
        *self.raw_fields_count.m() = (*self.raw_fields_count).wrapping_add(raw_fields_count_in_object);
    }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        *self.tagged_fields_count.m() = (*self.tagged_fields_count).wrapping_add(end.sub(start.base));
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_maybe_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        *self.tagged_fields_count.m() = (*self.tagged_fields_count).wrapping_add(end.sub(start.base));
    }

    #[inline(always)]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        *self.tagged_fields_count.m() = (*self.tagged_fields_count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_code_target(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        // InstructionStream target is most likely encoded as a relative 32-bit
        // offset and not as a full tagged value, so there's nothing to count.
    }

    #[inline]
    pub unsafe fn visit_embedded_pointer(&self, host: Tagged<InstructionStream>, rinfo: Ptr<RelocInfo>) {
        *self.tagged_fields_count.m() = (*self.tagged_fields_count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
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
        type_info: ptr::null(),
        slots: FieldStatsCollectorVtable {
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
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer(
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
        },
    },));

impl FieldStatsCollector {
    pub unsafe fn get_inobject_field_stats(&self, map: Tagged<Map>) -> JSObjectFieldStats {
        let iter = self.field_stats_cache.find_mut_2(map.p());
        if !eq(iter, self.field_stats_cache.end_mut()) {
            return iter.second;
        }
        // Iterate descriptor array and calculate stats.
        let stats = JSObjectFieldStats::new();
        stats.set_embedded_fields_count(JSObject::get_embedder_field_count_with_map(map) as u32);
        if !map.is_dictionary_map() {
            let descriptors = map.instance_descriptors();
            let range = map.iterate_own_descriptors();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let descriptor = begin.deref();
                let details = descriptors.get_details(descriptor);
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
                begin.inc();
            }
        }
        self.field_stats_cache.insert_value_2(Ptr::to(&mut make_pair::<
            Ptr<Tagged<Map>>,
            Ptr<JSObjectFieldStats>,
            _,
            _,
            Tagged<Map>,
            JSObjectFieldStats,
        >(map, stats)));
        stats
    }
}

impl ObjectStats {
    pub unsafe fn clear_object_stats(&self, clear_last_time_stats: bool) {
        rt::memset_inline(
            self.object_counts.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            self.object_sizes.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            self.over_allocated.p().cast::<rt::c_void>(),
            0i32,
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            self.size_histogram[0].p().cast::<rt::c_void>(),
            0i32,
            size_of::<[[usize; Self::NUMBER_OF_BUCKETS as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        rt::memset_inline(
            self.over_allocated_histogram[0].p().cast::<rt::c_void>(),
            0i32,
            size_of::<[[usize; Self::NUMBER_OF_BUCKETS as usize]; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        if clear_last_time_stats {
            rt::memset_inline(
                self.object_counts_last_time.p().cast::<rt::c_void>(),
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
            rt::memset_inline(
                self.object_sizes_last_time.p().cast::<rt::c_void>(),
                0i32,
                size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
            );
        }
        self.m().tagged_fields_count = 0;
        self.m().embedder_fields_count = 0;
        self.m().inobject_smi_fields_count = 0;
        self.m().boxed_double_fields_count = 0;
        self.m().string_data_count = 0;
        self.m().raw_fields_count = 0;
        self.objects_main.clear();
        self.objects_trusted.clear();
        self.objects_code.clear();
    }
}

/// Tell the compiler to never inline this: occasionally, the optimizer will
/// decide to inline this and unroll the loop, making the compiled code more than
/// 100KB larger.
#[inline(never)]
pub unsafe fn print_json_array(array: Ptr<usize>, len: i32) {
    printf(c"[ ".p(), rt::va!());
    for i in 0..len {
        printf(c"%zu".p(), rt::va!(*array.offset(i as isize)));
        if i != len - 1 {
            printf(c", ".p(), rt::va!());
        }
    }
    printf(c" ]".p(), rt::va!());
}

#[inline(never)]
pub unsafe fn dump_json_array(stream: Ptr<stringstream>, array: Ptr<usize>, len: i32) {
    print_usize(
        stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
        Ptr::to(&mut print_collection(Vector::with_data(array, len as usize))),
    );
}

impl ObjectStats {
    pub unsafe fn print_key_and_id(&self, key: Ptr<i8>, gc_count: GCEpoch) {
        printf(
            c"\"isolate\": \"%p\", \"id\": %d, \"key\": \"%s\", ".p(),
            rt::va!(self.isolate().cast::<rt::c_void>(), *gc_count.value_mut(), key),
        );
    }

    /// The following functions are excluded from inline to reduce the overall
    /// binary size of VB. On x64 this save around 80KB.
    #[inline(never)]
    pub unsafe fn print_instance_type_json(&self, key: Ptr<i8>, gc_count: GCEpoch, name: Ptr<i8>, index: i32) {
        printf(c"{ ".p(), rt::va!());
        self.print_key_and_id(key, gc_count);
        printf(c"\"type\": \"instance_type_data\", ".p(), rt::va!());
        printf(c"\"instance_type\": %d, ".p(), rt::va!(index));
        printf(c"\"instance_type_name\": \"%s\", ".p(), rt::va!(name));
        printf(c"\"overall\": %zu, ".p(), rt::va!(*self.object_sizes.p().cast::<usize>().offset(index as isize)));
        printf(c"\"count\": %zu, ".p(), rt::va!(*self.object_counts.p().cast::<usize>().offset(index as isize)));
        printf(
            c"\"over_allocated\": %zu, ".p(),
            rt::va!(*self.over_allocated.p().cast::<usize>().offset(index as isize)),
        );
        printf(c"\"histogram\": ".p(), rt::va!());
        print_json_array(self.size_histogram[0].p().offset(index as isize).cast(), Self::NUMBER_OF_BUCKETS);
        printf(c",".p(), rt::va!());
        printf(c"\"over_allocated_histogram\": ".p(), rt::va!());
        print_json_array(self.over_allocated_histogram[0].p().offset(index as isize).cast(), Self::NUMBER_OF_BUCKETS);
        printf(c" }\n".p(), rt::va!());
    }

    pub unsafe fn print_json(&self, mut key: Ptr<i8>) {
        let time = self.isolate().time_millis_since_init();
        let mut gc_count = self.heap().gc_count();
        // gc_descriptor
        printf(c"{ ".p(), rt::va!());
        self.print_key_and_id(key, gc_count);
        printf(c"\"type\": \"gc_descriptor\", \"time\": %f }\n".p(), rt::va!(time));
        // field_data
        printf(c"{ ".p(), rt::va!());
        self.print_key_and_id(key, gc_count);
        printf(c"\"type\": \"field_data\"".p(), rt::va!());
        printf(c", \"tagged_fields\": %zu".p(), rt::va!(self.tagged_fields_count.wrapping_mul(TAGGED_SIZE as usize)));
        printf(
            c", \"embedder_fields\": %zu".p(),
            rt::va!(self.embedder_fields_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE as usize)),
        );
        printf(
            c", \"inobject_smi_fields\": %zu".p(),
            rt::va!(self.inobject_smi_fields_count.wrapping_mul(TAGGED_SIZE as usize)),
        );
        printf(
            c", \"boxed_double_fields\": %zu".p(),
            rt::va!(self.boxed_double_fields_count.wrapping_mul(DOUBLE_SIZE as usize)),
        );
        printf(c", \"string_data\": %zu".p(), rt::va!(self.string_data_count.wrapping_mul(TAGGED_SIZE as usize)));
        printf(
            c", \"other_raw_fields\": %zu".p(),
            rt::va!(self.raw_fields_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize)),
        );
        printf(c" }\n".p(), rt::va!());
        // bucket_sizes
        printf(c"{ ".p(), rt::va!());
        self.print_key_and_id(key, gc_count);
        printf(c"\"type\": \"bucket_sizes\", \"sizes\": [ ".p(), rt::va!());
        for i in 0..Self::NUMBER_OF_BUCKETS {
            printf(c"%d".p(), rt::va!(1i32 << (Self::FIRST_BUCKET_SHIFT + i)));
            if i != Self::NUMBER_OF_BUCKETS - 1 {
                printf(c", ".p(), rt::va!());
            }
        }
        printf(c" ] }\n".p(), rt::va!());
        self.print_instance_type_json(
            key,
            gc_count,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SEQ_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CONS_TWO_BYTE_STRING_TYPE".p(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SLICED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"THIN_TWO_BYTE_STRING_TYPE".p(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SEQ_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CONS_ONE_BYTE_STRING_TYPE".p(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SLICED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"THIN_ONE_BYTE_STRING_TYPE".p(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"SYMBOL_TYPE".p(), instance_types::SYMBOL_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"BIG_INT_BASE_TYPE".p(),
            instance_types::BIG_INT_BASE_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"HEAP_NUMBER_TYPE".p(), instance_types::HEAP_NUMBER_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"ODDBALL_TYPE".p(), instance_types::ODDBALL_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ASYNC_RESUME_TASK_TYPE".p(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CALLABLE_TASK_TYPE".p(),
            instance_types::CALLABLE_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CALLBACK_TASK_TYPE".p(),
            instance_types::CALLBACK_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"LOAD_HANDLER_TYPE".p(),
            instance_types::LOAD_HANDLER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STORE_HANDLER_TYPE".p(),
            instance_types::STORE_HANDLER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ACCESS_CHECK_INFO_TYPE".p(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ACCESSOR_PAIR_TYPE".p(),
            instance_types::ACCESSOR_PAIR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".p(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ASYNC_GENERATOR_REQUEST_TYPE".p(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"BREAK_POINT_TYPE".p(), instance_types::BREAK_POINT_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"BREAK_POINT_INFO_TYPE".p(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BYTECODE_WRAPPER_TYPE".p(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CALL_SITE_INFO_TYPE".p(),
            instance_types::CALL_SITE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CLASS_BOILERPLATE_TYPE".p(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CLASS_POSITIONS_TYPE".p(),
            instance_types::CLASS_POSITIONS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CODE_WRAPPER_TYPE".p(),
            instance_types::CODE_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".p(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"ENUM_CACHE_TYPE".p(), instance_types::ENUM_CACHE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"ERROR_STACK_DATA_TYPE".p(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_CELL_TYPE".p(),
            instance_types::FEEDBACK_CELL_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".p(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".p(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MODULE_REQUEST_TYPE".p(),
            instance_types::MODULE_REQUEST_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROMISE_CAPABILITY_TYPE".p(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROMISE_REACTION_TYPE".p(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".p(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_INFO_TYPE".p(),
            instance_types::PROTOTYPE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".p(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REG_EXP_DATA_WRAPPER_TYPE".p(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"SCRIPT_TYPE".p(), instance_types::SCRIPT_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_OR_MODULE_TYPE".p(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".p(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STACK_FRAME_INFO_TYPE".p(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STACK_TRACE_INFO_TYPE".p(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".p(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"TUPLE2_TYPE".p(), instance_types::TUPLE2_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_EXCEPTION_TAG_TYPE".p(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REG_EXP_DATA_TYPE".p(),
            instance_types::REG_EXP_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ATOM_REG_EXP_DATA_TYPE".p(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"IR_REG_EXP_DATA_TYPE".p(),
            instance_types::IR_REG_EXP_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BYTECODE_ARRAY_TYPE".p(),
            instance_types::BYTECODE_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"CODE_TYPE".p(), instance_types::CODE_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"DEBUG_INFO_TYPE".p(), instance_types::DEBUG_INFO_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"INTERPRETER_DATA_TYPE".p(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_TYPE".p(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_INTERNAL_FUNCTION_TYPE".p(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_SUSPENDER_OBJECT_TYPE".p(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".p(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTECTED_FIXED_ARRAY_TYPE".p(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TRUSTED_BYTE_ARRAY_TYPE".p(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TRUSTED_FIXED_ARRAY_TYPE".p(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INSTRUCTION_STREAM_TYPE".p(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".p(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TRUSTED_FOREIGN_TYPE".p(),
            instance_types::TRUSTED_FOREIGN_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".p(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_IMPORT_DATA_TYPE".p(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"MAP_TYPE".p(), instance_types::MAP_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_TYPE".p(),
            instance_types::WASM_CUSTOM_MAP_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"FOREIGN_TYPE".p(), instance_types::FOREIGN_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"FIXED_ARRAY_TYPE".p(), instance_types::FIXED_ARRAY_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"HASH_TABLE_TYPE".p(), instance_types::HASH_TABLE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"EPHEMERON_HASH_TABLE_TYPE".p(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"GLOBAL_DICTIONARY_TYPE".p(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"NAME_DICTIONARY_TYPE".p(),
            instance_types::NAME_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".p(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"NUMBER_DICTIONARY_TYPE".p(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REGISTERED_SYMBOL_TABLE_TYPE".p(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SIMPLE_NAME_DICTIONARY_TYPE".p(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".p(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ORDERED_HASH_MAP_TYPE".p(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ORDERED_HASH_SET_TYPE".p(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ORDERED_NAME_DICTIONARY_TYPE".p(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TRANSITION_ARRAY_TYPE".p(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"BYTE_ARRAY_TYPE".p(), instance_types::BYTE_ARRAY_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".p(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FIXED_DOUBLE_ARRAY_TYPE".p(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REG_EXP_MATCH_INFO_TYPE".p(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".p(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"AWAIT_CONTEXT_TYPE".p(),
            instance_types::AWAIT_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BLOCK_CONTEXT_TYPE".p(),
            instance_types::BLOCK_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CATCH_CONTEXT_TYPE".p(),
            instance_types::CATCH_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".p(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EVAL_CONTEXT_TYPE".p(),
            instance_types::EVAL_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FUNCTION_CONTEXT_TYPE".p(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MODULE_CONTEXT_TYPE".p(),
            instance_types::MODULE_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"NATIVE_CONTEXT_TYPE".p(),
            instance_types::NATIVE_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TYPE".p(),
            instance_types::SCRIPT_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WITH_CONTEXT_TYPE".p(),
            instance_types::WITH_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_BITSET_TYPE_TYPE".p(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".p(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".p(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_UNION_TYPE_TYPE".p(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_MAP_TYPE".p(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SMALL_ORDERED_HASH_SET_TYPE".p(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".p(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_TYPE".p(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_TEMPLATE_INFO_TYPE".p(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".p(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SOURCE_TEXT_MODULE_TYPE".p(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SYNTHETIC_MODULE_TYPE".p(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ACCESSOR_INFO_TYPE".p(),
            instance_types::ACCESSOR_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ALLOCATION_SITE_TYPE".p(),
            instance_types::ALLOCATION_SITE_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"ARRAY_LIST_TYPE".p(), instance_types::ARRAY_LIST_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"CELL_TYPE".p(), instance_types::CELL_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"CONTEXT_CELL_TYPE".p(),
            instance_types::CONTEXT_CELL_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"COVERAGE_INFO_TYPE".p(),
            instance_types::COVERAGE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CPP_GCMANAGED_BASE_TYPE".p(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".p(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DESCRIPTOR_ARRAY_TYPE".p(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DOUBLE_STRING_CACHE_TYPE".p(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EMBEDDER_DATA_ARRAY_TYPE".p(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_METADATA_TYPE".p(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_TYPE".p(),
            instance_types::FEEDBACK_VECTOR_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"FILLER_TYPE".p(), instance_types::FILLER_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"FREE_SPACE_TYPE".p(), instance_types::FREE_SPACE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"HASH_SEED_WRAPPER_TYPE".p(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"HOLE_TYPE".p(), instance_types::HOLE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"INTERCEPTOR_INFO_TYPE".p(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MEGA_DOM_HANDLER_TYPE".p(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".p(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PREPARSE_DATA_TYPE".p(),
            instance_types::PREPARSE_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROPERTY_ARRAY_TYPE".p(),
            instance_types::PROPERTY_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROPERTY_CELL_TYPE".p(),
            instance_types::PROPERTY_CELL_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"SCOPE_INFO_TYPE".p(), instance_types::SCOPE_INFO_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_CONTEXT_TABLE_TYPE".p(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SHARED_FUNCTION_INFO_TYPE".p(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"SORT_STATE_TYPE".p(), instance_types::SORT_STATE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"SWISS_NAME_DICTIONARY_TYPE".p(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".p(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_CONTINUATION_OBJECT_TYPE".p(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_FAST_API_CALL_DATA_TYPE".p(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_FUNC_REF_TYPE".p(),
            instance_types::WASM_FUNC_REF_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"WASM_NULL_TYPE".p(), instance_types::WASM_NULL_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_RESUME_DATA_TYPE".p(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_STACK_OBJECT_TYPE".p(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_STRING_VIEW_ITER_TYPE".p(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TYPE_INFO_TYPE".p(),
            instance_types::WASM_TYPE_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WEAK_ARRAY_LIST_TYPE".p(),
            instance_types::WEAK_ARRAY_LIST_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"WEAK_CELL_TYPE".p(), instance_types::WEAK_CELL_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"WASM_ARRAY_TYPE".p(), instance_types::WASM_ARRAY_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"WASM_STRUCT_TYPE".p(), instance_types::WASM_STRUCT_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_PROXY_TYPE".p(), instance_types::JS_PROXY_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_OBJECT_TYPE".p(), instance_types::JS_OBJECT_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MODULE_NAMESPACE_TYPE".p(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".p(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_GLOBAL_OBJECT_TYPE".p(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_GLOBAL_PROXY_TYPE".p(),
            instance_types::JS_GLOBAL_PROXY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SPECIAL_API_OBJECT_TYPE".p(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_PRIMITIVE_WRAPPER_TYPE".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_API_OBJECT_TYPE".p(),
            instance_types::JS_API_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".p(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DATA_VIEW_TYPE".p(),
            instance_types::JS_DATA_VIEW_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".p(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TYPED_ARRAY_TYPE".p(),
            instance_types::JS_TYPED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".p(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARRAY_BUFFER_TYPE".p(),
            instance_types::JS_ARRAY_BUFFER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".p(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".p(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_CLASS_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_BOUND_FUNCTION_TYPE".p(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_WRAPPED_FUNCTION_TYPE".p(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_OBJECT_PROTOTYPE_TYPE".p(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_PROMISE_PROTOTYPE_TYPE".p(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_REG_EXP_PROTOTYPE_TYPE".p(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SET_PROTOTYPE_TYPE".p(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".p(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_DROP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_MAP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MAP_KEY_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MAP_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SET_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".p(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".p(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".p(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_GENERATOR_OBJECT_TYPE".p(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".p(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".p(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_MAP_TYPE".p(), instance_types::JS_MAP_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_SET_TYPE".p(), instance_types::JS_SET_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".p(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_PROMISE_TYPE".p(), instance_types::JS_PROMISE_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_WEAK_MAP_TYPE".p(), instance_types::JS_WEAK_MAP_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_WEAK_SET_TYPE".p(), instance_types::JS_WEAK_SET_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARGUMENTS_OBJECT_TYPE".p(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_ARRAY_TYPE".p(), instance_types::JS_ARRAY_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARRAY_ITERATOR_TYPE".p(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".p(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_COLLATOR_TYPE".p(), instance_types::JS_COLLATOR_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".p(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_DATE_TYPE".p(), instance_types::JS_DATE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DATE_TIME_FORMAT_TYPE".p(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DISPLAY_NAMES_TYPE".p(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_DURATION_FORMAT_TYPE".p(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_ERROR_TYPE".p(), instance_types::JS_ERROR_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_EXTERNAL_OBJECT_TYPE".p(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_FINALIZATION_REGISTRY_TYPE".p(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_LIST_FORMAT_TYPE".p(),
            instance_types::JS_LIST_FORMAT_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_LOCALE_TYPE".p(), instance_types::JS_LOCALE_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_MESSAGE_OBJECT_TYPE".p(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_NUMBER_FORMAT_TYPE".p(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_PLURAL_RULES_TYPE".p(),
            instance_types::JS_PLURAL_RULES_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_RAW_JSON_TYPE".p(), instance_types::JS_RAW_JSON_TYPE as i32);
        self.print_instance_type_json(key, gc_count, c"JS_REG_EXP_TYPE".p(), instance_types::JS_REG_EXP_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".p(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".p(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SEGMENT_ITERATOR_TYPE".p(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SEGMENTER_TYPE".p(),
            instance_types::JS_SEGMENTER_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_SEGMENTS_TYPE".p(), instance_types::JS_SEGMENTS_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_SHADOW_REALM_TYPE".p(),
            instance_types::JS_SHADOW_REALM_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_STRING_ITERATOR_TYPE".p(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_DURATION_TYPE".p(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_INSTANT_TYPE".p(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_V8_BREAK_ITERATOR_TYPE".p(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".p(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(key, gc_count, c"JS_WEAK_REF_TYPE".p(), instance_types::JS_WEAK_REF_TYPE as i32);
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".p(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_EXCEPTION_PACKAGE_TYPE".p(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_GLOBAL_OBJECT_TYPE".p(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_INSTANCE_OBJECT_TYPE".p(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_MEMORY_OBJECT_TYPE".p(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_MODULE_OBJECT_TYPE".p(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_SUSPENDING_OBJECT_TYPE".p(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TABLE_OBJECT_TYPE".p(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TAG_OBJECT_TYPE".p(),
            instance_types::WASM_TAG_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_VALUE_OBJECT_TYPE".p(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BYTECODE_HANDLER".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_HANDLER as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FOR_TESTING".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FOR_TESTING_JS".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING_JS as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BUILTIN".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BUILTIN as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REGEXP".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_FUNCTION as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TO_CAPI_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_CAPI_FUNCTION as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_TO_JS_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_JS_FUNCTION as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_TO_WASM_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_TO_WASM_FUNCTION as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"C_WASM_ENTRY".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::C_WASM_ENTRY as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"INTERPRETED_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::INTERPRETED_FUNCTION as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BASELINE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BASELINE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAGLEV".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAGLEV as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"TURBOFAN_JS".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::TURBOFAN_JS as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASM_STACK_ENTRY".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_STACK_ENTRY as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ARRAY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BOILERPLATE_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"COW_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::COW_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DEOPTIMIZATION_DATA_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DEPENDENT_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPENDENT_CODE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"EMBEDDED_OBJECT_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::EMBEDDED_OBJECT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ENUM_KEYS_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_KEYS_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"ENUM_INDICES_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_INDICES_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_HEADER_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"GLOBAL_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"GLOBAL_PROPERTIES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_PROPERTIES_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_ARRAY_BOILERPLATE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_COLLECTION_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_COLLECTION_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_OBJECT_BOILERPLATE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"JS_UNCOMPILED_FUNCTION_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_DEPRECATED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DEPRECATED_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_PROTOTYPE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"MAP_STABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_STABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"NUMBER_STRING_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::NUMBER_STRING_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_ELEMENTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OBJECT_TO_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_TO_CODE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OPTIMIZED_CODE_LITERALS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"OTHER_CONTEXT_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OTHER_CONTEXT_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"PROTOTYPE_USERS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_USERS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"REGEXP_MULTIPLE_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"RELOC_INFO_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RELOC_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"RETAINED_MAPS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RETAINED_MAPS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_LIST_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_LIST_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_INFOS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_INFOS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SERIALIZED_OBJECTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SERIALIZED_OBJECTS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STRING_SPLIT_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_SPLIT_CACHE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"SOURCE_POSITION_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE as i32,
        );
        self.print_instance_type_json(
            key,
            gc_count,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE as i32,
        );
        if V8_FLAGS.trace_gc_object_stats_all_objects.to_value() {
            let print_objects = PrintJSONClosure { this_: self.p(), key: key.p(), gc_count: gc_count.p() };
            print_objects.call(c"main".p(), self.objects_main.p());
            print_objects.call(c"trusted".p(), self.objects_trusted.p());
            print_objects.call(c"code".p(), self.objects_code.p());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintJSONClosure {
    pub this_: Ptr<ObjectStats>,
    pub key: Ptr<Ptr<i8>>,
    pub gc_count: Ptr<GCEpoch>,
}

impl PrintJSONClosure {
    #[inline]
    pub unsafe fn call(
        &self,
        cage: Ptr<i8>,
        objects: Ptr<vector<ObjectStatsObjectData, allocator<ObjectStatsObjectData>>>,
    ) {
        sort_with_comp_2::<
            _,
            Ptr<ObjectStatsObjectData>,
            Ptr<ObjectStatsObjectData>,
            __unwrap_iter_impl<__wrap_iter<Ptr<ObjectStatsObjectData>>>,
        >(
            objects.begin_mut(),
            objects.end_mut(),
            |a: Ptr<ObjectStatsObjectData>, b: Ptr<ObjectStatsObjectData>| -> bool {
                // Sort by increasing address, increasing type, and decreasing
                // size, in that order. Same address and increasing type will
                // flush out virtual objects that overlap a real object, like
                // wasted descriptor array space.
                if a.address == b.address {
                    if a.type_ == b.type_ {
                        return a.size > b.size;
                    }
                    return a.type_ < b.type_;
                }
                a.address < b.address
            },
        );
        printf(c"{ ".p(), rt::va!());
        self.this_.print_key_and_id(*self.key, *self.gc_count);
        printf(c"\"type\": \"objects\", \"cage\": \"%s\", \"data\": [".p(), rt::va!(cage));
        let mut first = true;
        let mut prev_address: u32 = 0;
        for data in rt::each(objects.begin_mut().__i, objects.end_mut().__i) {
            if data.address == prev_address {
                continue;
            }
            if !first {
                printf(c",".p(), rt::va!());
            }
            printf(c"[%u, %zu, %d]".p(), rt::va!(data.address, data.size, data.type_));
            prev_address = data.address;
            first = false;
        }
        printf(c"] }\n".p(), rt::va!());
    }
}

impl ObjectStats {
    #[inline(never)]
    pub unsafe fn dump_instance_type_data(&self, stream: Ptr<stringstream>, name: Ptr<i8>, index: i32) {
        print_str(
            print_str(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"".p()), name),
            c"\":{".p(),
        );
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"type\":".p())
                .shl_i32(index),
            c",".p(),
        );
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"overall\":".p())
                .shl_usize(*self.object_sizes.p().cast::<usize>().offset(index as isize)),
            c",".p(),
        );
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"count\":".p())
                .shl_usize(*self.object_counts.p().cast::<usize>().offset(index as isize)),
            c",".p(),
        );
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"over_allocated\":".p())
                .shl_usize(*self.over_allocated.p().cast::<usize>().offset(index as isize)),
            c",".p(),
        );
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"histogram\":".p());
        dump_json_array(stream, self.size_histogram[0].p().offset(index as isize).cast(), Self::NUMBER_OF_BUCKETS);
        print_str(
            stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            c",\"over_allocated_histogram\":".p(),
        );
        dump_json_array(
            stream,
            self.over_allocated_histogram[0].p().offset(index as isize).cast(),
            Self::NUMBER_OF_BUCKETS,
        );
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"},".p());
    }

    pub unsafe fn dump(&self, stream: Ptr<stringstream>) {
        let time = self.isolate().time_millis_since_init();
        let gc_count = self.heap().gc_count();
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"{".p());
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"isolate\":\"".p())
                .shl_void(self.isolate().cast()),
            c"\",".p(),
        );
        print_str(
            print_gc_epoch(
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"id\":".p()),
                gc_count.p(),
            ),
            c",".p(),
        );
        print_str(
            print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"time\":".p())
                .shl_f64(time),
            c",".p(),
        );
        // field_data
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"field_data\":{".p());
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"tagged_fields\":".p())
            .shl_usize(self.tagged_fields_count.wrapping_mul(TAGGED_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\"embedder_fields\":".p())
            .shl_usize(self.embedder_fields_count.wrapping_mul(EMBEDDER_DATA_SLOT_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\"inobject_smi_fields\": ".p())
            .shl_usize(self.inobject_smi_fields_count.wrapping_mul(TAGGED_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\"boxed_double_fields\": ".p())
            .shl_usize(self.boxed_double_fields_count.wrapping_mul(DOUBLE_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\"string_data\": ".p())
            .shl_usize(self.string_data_count.wrapping_mul(TAGGED_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",\"other_raw_fields\":".p())
            .shl_usize(self.raw_fields_count.wrapping_mul(SYSTEM_POINTER_SIZE as usize));
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}, ".p());
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"bucket_sizes\":[".p());
        for i in 0..Self::NUMBER_OF_BUCKETS {
            stream
                .cast::<u8>()
                .add(offset_of!(stringstream, vptr_16))
                .cast::<ostream>()
                .shl_i32(1 << (Self::FIRST_BUCKET_SHIFT + i));
            if i != Self::NUMBER_OF_BUCKETS - 1 {
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c",".p());
            }
        }
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"],".p());
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"type_data\":{".p());
        self.dump_instance_type_data(
            stream,
            c"INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_INTERNALIZED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SEQ_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"CONS_TWO_BYTE_STRING_TYPE".p(),
            instance_types::CONS_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SLICED_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SLICED_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"THIN_TWO_BYTE_STRING_TYPE".p(),
            instance_types::THIN_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SEQ_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"CONS_ONE_BYTE_STRING_TYPE".p(),
            instance_types::CONS_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SLICED_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SLICED_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"THIN_ONE_BYTE_STRING_TYPE".p(),
            instance_types::THIN_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_SEQ_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_SEQ_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_UNCACHED_EXTERNAL_TWO_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE".p(),
            instance_types::SHARED_UNCACHED_EXTERNAL_ONE_BYTE_STRING_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"SYMBOL_TYPE".p(), instance_types::SYMBOL_TYPE as i32);
        self.dump_instance_type_data(stream, c"BIG_INT_BASE_TYPE".p(), instance_types::BIG_INT_BASE_TYPE as i32);
        self.dump_instance_type_data(stream, c"HEAP_NUMBER_TYPE".p(), instance_types::HEAP_NUMBER_TYPE as i32);
        self.dump_instance_type_data(stream, c"ODDBALL_TYPE".p(), instance_types::ODDBALL_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"PROMISE_FULFILL_REACTION_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_FULFILL_REACTION_JOB_TASK_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROMISE_REJECT_REACTION_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_REJECT_REACTION_JOB_TASK_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ASYNC_RESUME_TASK_TYPE".p(),
            instance_types::ASYNC_RESUME_TASK_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"CALLABLE_TASK_TYPE".p(), instance_types::CALLABLE_TASK_TYPE as i32);
        self.dump_instance_type_data(stream, c"CALLBACK_TASK_TYPE".p(), instance_types::CALLBACK_TASK_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE".p(),
            instance_types::PROMISE_RESOLVE_THENABLE_JOB_TASK_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"LOAD_HANDLER_TYPE".p(), instance_types::LOAD_HANDLER_TYPE as i32);
        self.dump_instance_type_data(stream, c"STORE_HANDLER_TYPE".p(), instance_types::STORE_HANDLER_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"ACCESS_CHECK_INFO_TYPE".p(),
            instance_types::ACCESS_CHECK_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"ACCESSOR_PAIR_TYPE".p(), instance_types::ACCESSOR_PAIR_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"ALIASED_ARGUMENTS_ENTRY_TYPE".p(),
            instance_types::ALIASED_ARGUMENTS_ENTRY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::ARRAY_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ASYNC_GENERATOR_REQUEST_TYPE".p(),
            instance_types::ASYNC_GENERATOR_REQUEST_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"BREAK_POINT_TYPE".p(), instance_types::BREAK_POINT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"BREAK_POINT_INFO_TYPE".p(),
            instance_types::BREAK_POINT_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BYTECODE_WRAPPER_TYPE".p(),
            instance_types::BYTECODE_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"CALL_SITE_INFO_TYPE".p(), instance_types::CALL_SITE_INFO_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"CLASS_BOILERPLATE_TYPE".p(),
            instance_types::CLASS_BOILERPLATE_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"CLASS_POSITIONS_TYPE".p(), instance_types::CLASS_POSITIONS_TYPE as i32);
        self.dump_instance_type_data(stream, c"CODE_WRAPPER_TYPE".p(), instance_types::CODE_WRAPPER_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"DEBUG_SCRIPT_SCOPE_INFO_TYPE".p(),
            instance_types::DEBUG_SCRIPT_SCOPE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"ENUM_CACHE_TYPE".p(), instance_types::ENUM_CACHE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"ERROR_STACK_DATA_TYPE".p(),
            instance_types::ERROR_STACK_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"FEEDBACK_CELL_TYPE".p(), instance_types::FEEDBACK_CELL_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"FOR_IN_ENUMERATOR_HOLDER_TYPE".p(),
            instance_types::FOR_IN_ENUMERATOR_HOLDER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FUNCTION_TEMPLATE_RARE_DATA_TYPE".p(),
            instance_types::FUNCTION_TEMPLATE_RARE_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"MODULE_REQUEST_TYPE".p(), instance_types::MODULE_REQUEST_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"PROMISE_CAPABILITY_TYPE".p(),
            instance_types::PROMISE_CAPABILITY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROMISE_REACTION_TYPE".p(),
            instance_types::PROMISE_REACTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROPERTY_DESCRIPTOR_OBJECT_TYPE".p(),
            instance_types::PROPERTY_DESCRIPTOR_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"PROTOTYPE_INFO_TYPE".p(), instance_types::PROTOTYPE_INFO_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"PROTOTYPE_SHARED_CLOSURE_INFO_TYPE".p(),
            instance_types::PROTOTYPE_SHARED_CLOSURE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REG_EXP_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::REG_EXP_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REG_EXP_DATA_WRAPPER_TYPE".p(),
            instance_types::REG_EXP_DATA_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"SCRIPT_TYPE".p(), instance_types::SCRIPT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_OR_MODULE_TYPE".p(),
            instance_types::SCRIPT_OR_MODULE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE".p(),
            instance_types::SOURCE_TEXT_MODULE_INFO_ENTRY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"STACK_FRAME_INFO_TYPE".p(),
            instance_types::STACK_FRAME_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"STACK_TRACE_INFO_TYPE".p(),
            instance_types::STACK_TRACE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TEMPLATE_OBJECT_DESCRIPTION_TYPE".p(),
            instance_types::TEMPLATE_OBJECT_DESCRIPTION_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"TUPLE2_TYPE".p(), instance_types::TUPLE2_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_EXCEPTION_TAG_TYPE".p(),
            instance_types::WASM_EXCEPTION_TAG_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITH_PREPARSE_DATA_AND_JOB_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE".p(),
            instance_types::UNCOMPILED_DATA_WITHOUT_PREPARSE_DATA_WITH_JOB_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"REG_EXP_DATA_TYPE".p(), instance_types::REG_EXP_DATA_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"ATOM_REG_EXP_DATA_TYPE".p(),
            instance_types::ATOM_REG_EXP_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"IR_REG_EXP_DATA_TYPE".p(), instance_types::IR_REG_EXP_DATA_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_FUNCTION_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_CAPI_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_CAPI_FUNCTION_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_EXPORTED_FUNCTION_DATA_TYPE".p(),
            instance_types::WASM_EXPORTED_FUNCTION_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"BYTECODE_ARRAY_TYPE".p(), instance_types::BYTECODE_ARRAY_TYPE as i32);
        self.dump_instance_type_data(stream, c"CODE_TYPE".p(), instance_types::CODE_TYPE as i32);
        self.dump_instance_type_data(stream, c"DEBUG_INFO_TYPE".p(), instance_types::DEBUG_INFO_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"INTERPRETER_DATA_TYPE".p(),
            instance_types::INTERPRETER_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_DISPATCH_TABLE_TYPE".p(),
            instance_types::WASM_DISPATCH_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_INTERNAL_FUNCTION_TYPE".p(),
            instance_types::WASM_INTERNAL_FUNCTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_SUSPENDER_OBJECT_TYPE".p(),
            instance_types::WASM_SUSPENDER_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_TRUSTED_INSTANCE_DATA_TYPE".p(),
            instance_types::WASM_TRUSTED_INSTANCE_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTECTED_FIXED_ARRAY_TYPE".p(),
            instance_types::PROTECTED_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTECTED_WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::PROTECTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TRUSTED_BYTE_ARRAY_TYPE".p(),
            instance_types::TRUSTED_BYTE_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TRUSTED_FIXED_ARRAY_TYPE".p(),
            instance_types::TRUSTED_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TRUSTED_WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::TRUSTED_WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INSTRUCTION_STREAM_TYPE".p(),
            instance_types::INSTRUCTION_STREAM_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_FUNCTION_INFO_WRAPPER_TYPE".p(),
            instance_types::SHARED_FUNCTION_INFO_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"TRUSTED_FOREIGN_TYPE".p(), instance_types::TRUSTED_FOREIGN_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE".p(),
            instance_types::WASM_DISPATCH_TABLE_FOR_IMPORTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_IMPORT_DATA_TYPE".p(),
            instance_types::WASM_IMPORT_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"MAP_TYPE".p(), instance_types::MAP_TYPE as i32);
        self.dump_instance_type_data(stream, c"WASM_CUSTOM_MAP_TYPE".p(), instance_types::WASM_CUSTOM_MAP_TYPE as i32);
        self.dump_instance_type_data(stream, c"FOREIGN_TYPE".p(), instance_types::FOREIGN_TYPE as i32);
        self.dump_instance_type_data(stream, c"FIXED_ARRAY_TYPE".p(), instance_types::FIXED_ARRAY_TYPE as i32);
        self.dump_instance_type_data(stream, c"HASH_TABLE_TYPE".p(), instance_types::HASH_TABLE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"EPHEMERON_HASH_TABLE_TYPE".p(),
            instance_types::EPHEMERON_HASH_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"GLOBAL_DICTIONARY_TYPE".p(),
            instance_types::GLOBAL_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"NAME_DICTIONARY_TYPE".p(), instance_types::NAME_DICTIONARY_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"NAME_TO_INDEX_HASH_TABLE_TYPE".p(),
            instance_types::NAME_TO_INDEX_HASH_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"NUMBER_DICTIONARY_TYPE".p(),
            instance_types::NUMBER_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REGISTERED_SYMBOL_TABLE_TYPE".p(),
            instance_types::REGISTERED_SYMBOL_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SIMPLE_NAME_DICTIONARY_TYPE".p(),
            instance_types::SIMPLE_NAME_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SIMPLE_NUMBER_DICTIONARY_TYPE".p(),
            instance_types::SIMPLE_NUMBER_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ORDERED_HASH_MAP_TYPE".p(),
            instance_types::ORDERED_HASH_MAP_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ORDERED_HASH_SET_TYPE".p(),
            instance_types::ORDERED_HASH_SET_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ORDERED_NAME_DICTIONARY_TYPE".p(),
            instance_types::ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WEAK_FIXED_ARRAY_TYPE".p(),
            instance_types::WEAK_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TRANSITION_ARRAY_TYPE".p(),
            instance_types::TRANSITION_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"BYTE_ARRAY_TYPE".p(), instance_types::BYTE_ARRAY_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"CLOSURE_FEEDBACK_CELL_ARRAY_TYPE".p(),
            instance_types::CLOSURE_FEEDBACK_CELL_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FIXED_DOUBLE_ARRAY_TYPE".p(),
            instance_types::FIXED_DOUBLE_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_BOILERPLATE_DESCRIPTION_TYPE".p(),
            instance_types::OBJECT_BOILERPLATE_DESCRIPTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REG_EXP_MATCH_INFO_TYPE".p(),
            instance_types::REG_EXP_MATCH_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SLOPPY_ARGUMENTS_ELEMENTS_TYPE".p(),
            instance_types::SLOPPY_ARGUMENTS_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE".p(),
            instance_types::WEAK_HOMOMORPHIC_FIXED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"AWAIT_CONTEXT_TYPE".p(), instance_types::AWAIT_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(stream, c"BLOCK_CONTEXT_TYPE".p(), instance_types::BLOCK_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(stream, c"CATCH_CONTEXT_TYPE".p(), instance_types::CATCH_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"DEBUG_EVALUATE_CONTEXT_TYPE".p(),
            instance_types::DEBUG_EVALUATE_CONTEXT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"EVAL_CONTEXT_TYPE".p(), instance_types::EVAL_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"FUNCTION_CONTEXT_TYPE".p(),
            instance_types::FUNCTION_CONTEXT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"MODULE_CONTEXT_TYPE".p(), instance_types::MODULE_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(stream, c"NATIVE_CONTEXT_TYPE".p(), instance_types::NATIVE_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(stream, c"SCRIPT_CONTEXT_TYPE".p(), instance_types::SCRIPT_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(stream, c"WITH_CONTEXT_TYPE".p(), instance_types::WITH_CONTEXT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_FLOAT64_RANGE_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_FLOAT64_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_FLOAT64_SET_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_WORD32_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD32_RANGE_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_WORD32_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD32_SET_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_WORD64_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD64_RANGE_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOSHAFT_WORD64_SET_TYPE_TYPE".p(),
            instance_types::TURBOSHAFT_WORD64_SET_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_BITSET_TYPE_TYPE".p(),
            instance_types::TURBOFAN_BITSET_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_HEAP_CONSTANT_TYPE_TYPE".p(),
            instance_types::TURBOFAN_HEAP_CONSTANT_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE".p(),
            instance_types::TURBOFAN_OTHER_NUMBER_CONSTANT_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_RANGE_TYPE_TYPE".p(),
            instance_types::TURBOFAN_RANGE_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_UNION_TYPE_TYPE".p(),
            instance_types::TURBOFAN_UNION_TYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SMALL_ORDERED_HASH_MAP_TYPE".p(),
            instance_types::SMALL_ORDERED_HASH_MAP_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SMALL_ORDERED_HASH_SET_TYPE".p(),
            instance_types::SMALL_ORDERED_HASH_SET_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SMALL_ORDERED_NAME_DICTIONARY_TYPE".p(),
            instance_types::SMALL_ORDERED_NAME_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FUNCTION_TEMPLATE_INFO_TYPE".p(),
            instance_types::FUNCTION_TEMPLATE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_TEMPLATE_INFO_TYPE".p(),
            instance_types::OBJECT_TEMPLATE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DICTIONARY_TEMPLATE_INFO_TYPE".p(),
            instance_types::DICTIONARY_TEMPLATE_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SOURCE_TEXT_MODULE_TYPE".p(),
            instance_types::SOURCE_TEXT_MODULE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SYNTHETIC_MODULE_TYPE".p(),
            instance_types::SYNTHETIC_MODULE_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"ACCESSOR_INFO_TYPE".p(), instance_types::ACCESSOR_INFO_TYPE as i32);
        self.dump_instance_type_data(stream, c"ALLOCATION_SITE_TYPE".p(), instance_types::ALLOCATION_SITE_TYPE as i32);
        self.dump_instance_type_data(stream, c"ARRAY_LIST_TYPE".p(), instance_types::ARRAY_LIST_TYPE as i32);
        self.dump_instance_type_data(stream, c"CELL_TYPE".p(), instance_types::CELL_TYPE as i32);
        self.dump_instance_type_data(stream, c"CONTEXT_CELL_TYPE".p(), instance_types::CONTEXT_CELL_TYPE as i32);
        self.dump_instance_type_data(stream, c"COVERAGE_INFO_TYPE".p(), instance_types::COVERAGE_INFO_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"CPP_GCMANAGED_BASE_TYPE".p(),
            instance_types::CPP_GCMANAGED_BASE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"CPP_HEAP_EXTERNAL_OBJECT_TYPE".p(),
            instance_types::CPP_HEAP_EXTERNAL_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DESCRIPTOR_ARRAY_TYPE".p(),
            instance_types::DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DOUBLE_STRING_CACHE_TYPE".p(),
            instance_types::DOUBLE_STRING_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EMBEDDER_DATA_ARRAY_TYPE".p(),
            instance_types::EMBEDDER_DATA_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_METADATA_TYPE".p(),
            instance_types::FEEDBACK_METADATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"FEEDBACK_VECTOR_TYPE".p(), instance_types::FEEDBACK_VECTOR_TYPE as i32);
        self.dump_instance_type_data(stream, c"FILLER_TYPE".p(), instance_types::FILLER_TYPE as i32);
        self.dump_instance_type_data(stream, c"FREE_SPACE_TYPE".p(), instance_types::FREE_SPACE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"HASH_SEED_WRAPPER_TYPE".p(),
            instance_types::HASH_SEED_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"HOLE_TYPE".p(), instance_types::HOLE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"INTERCEPTOR_INFO_TYPE".p(),
            instance_types::INTERCEPTOR_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MEGA_DOM_HANDLER_TYPE".p(),
            instance_types::MEGA_DOM_HANDLER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE".p(),
            instance_types::ON_HEAP_BASIC_BLOCK_PROFILER_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"PREPARSE_DATA_TYPE".p(), instance_types::PREPARSE_DATA_TYPE as i32);
        self.dump_instance_type_data(stream, c"PROPERTY_ARRAY_TYPE".p(), instance_types::PROPERTY_ARRAY_TYPE as i32);
        self.dump_instance_type_data(stream, c"PROPERTY_CELL_TYPE".p(), instance_types::PROPERTY_CELL_TYPE as i32);
        self.dump_instance_type_data(stream, c"SCOPE_INFO_TYPE".p(), instance_types::SCOPE_INFO_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_CONTEXT_TABLE_TYPE".p(),
            instance_types::SCRIPT_CONTEXT_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SHARED_FUNCTION_INFO_TYPE".p(),
            instance_types::SHARED_FUNCTION_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"SORT_STATE_TYPE".p(), instance_types::SORT_STATE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"SWISS_NAME_DICTIONARY_TYPE".p(),
            instance_types::SWISS_NAME_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNINITIALIZED_HEAP_NUMBER_TYPE".p(),
            instance_types::UNINITIALIZED_HEAP_NUMBER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_CONTINUATION_OBJECT_TYPE".p(),
            instance_types::WASM_CONTINUATION_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_FAST_API_CALL_DATA_TYPE".p(),
            instance_types::WASM_FAST_API_CALL_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"WASM_FUNC_REF_TYPE".p(), instance_types::WASM_FUNC_REF_TYPE as i32);
        self.dump_instance_type_data(stream, c"WASM_NULL_TYPE".p(), instance_types::WASM_NULL_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_RESUME_DATA_TYPE".p(),
            instance_types::WASM_RESUME_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_STACK_OBJECT_TYPE".p(),
            instance_types::WASM_STACK_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_STRING_VIEW_ITER_TYPE".p(),
            instance_types::WASM_STRING_VIEW_ITER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"WASM_TYPE_INFO_TYPE".p(), instance_types::WASM_TYPE_INFO_TYPE as i32);
        self.dump_instance_type_data(stream, c"WEAK_ARRAY_LIST_TYPE".p(), instance_types::WEAK_ARRAY_LIST_TYPE as i32);
        self.dump_instance_type_data(stream, c"WEAK_CELL_TYPE".p(), instance_types::WEAK_CELL_TYPE as i32);
        self.dump_instance_type_data(stream, c"WASM_ARRAY_TYPE".p(), instance_types::WASM_ARRAY_TYPE as i32);
        self.dump_instance_type_data(stream, c"WASM_STRUCT_TYPE".p(), instance_types::WASM_STRUCT_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_PROXY_TYPE".p(), instance_types::JS_PROXY_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_OBJECT_TYPE".p(), instance_types::JS_OBJECT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_MODULE_NAMESPACE_TYPE".p(),
            instance_types::JS_MODULE_NAMESPACE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_DEFERRED_MODULE_NAMESPACE_TYPE".p(),
            instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_GLOBAL_OBJECT_TYPE".p(),
            instance_types::JS_GLOBAL_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_GLOBAL_PROXY_TYPE".p(), instance_types::JS_GLOBAL_PROXY_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_SPECIAL_API_OBJECT_TYPE".p(),
            instance_types::JS_SPECIAL_API_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_PRIMITIVE_WRAPPER_TYPE".p(),
            instance_types::JS_PRIMITIVE_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_API_OBJECT_TYPE".p(), instance_types::JS_API_OBJECT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_LAST_DUMMY_API_OBJECT_TYPE".p(),
            instance_types::JS_LAST_DUMMY_API_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_DATA_VIEW_TYPE".p(), instance_types::JS_DATA_VIEW_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_RAB_GSAB_DATA_VIEW_TYPE".p(),
            instance_types::JS_RAB_GSAB_DATA_VIEW_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_TYPED_ARRAY_TYPE".p(), instance_types::JS_TYPED_ARRAY_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_DETACHED_TYPED_ARRAY_TYPE".p(),
            instance_types::JS_DETACHED_TYPED_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_ARRAY_BUFFER_TYPE".p(), instance_types::JS_ARRAY_BUFFER_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE".p(),
            instance_types::JS_FUNCTION_WITHOUT_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_FUNCTION_WITH_PROTOTYPE_TYPE".p(),
            instance_types::JS_FUNCTION_WITH_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::BIGINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::BIGUINT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::FLOAT64_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::INT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT16_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT32_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT8_CLAMPED_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::UINT8_TYPED_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ARRAY_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_ARRAY_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_PROMISE_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_PROMISE_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_REG_EXP_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_REG_EXP_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_CLASS_CONSTRUCTOR_TYPE".p(),
            instance_types::JS_CLASS_CONSTRUCTOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_BOUND_FUNCTION_TYPE".p(),
            instance_types::JS_BOUND_FUNCTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_WRAPPED_FUNCTION_TYPE".p(),
            instance_types::JS_WRAPPED_FUNCTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ARRAY_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_ARRAY_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_MAP_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_MAP_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_OBJECT_PROTOTYPE_TYPE".p(),
            instance_types::JS_OBJECT_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_PROMISE_PROTOTYPE_TYPE".p(),
            instance_types::JS_PROMISE_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_REG_EXP_PROTOTYPE_TYPE".p(),
            instance_types::JS_REG_EXP_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SET_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_SET_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SET_PROTOTYPE_TYPE".p(),
            instance_types::JS_SET_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_STRING_ITERATOR_PROTOTYPE_TYPE".p(),
            instance_types::JS_STRING_ITERATOR_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TYPED_ARRAY_PROTOTYPE_TYPE".p(),
            instance_types::JS_TYPED_ARRAY_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_CONCAT_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_CONCAT_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_DROP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_DROP_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_FILTER_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_FILTER_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_FLAT_MAP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_FLAT_MAP_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_MAP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_MAP_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_TAKE_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_TAKE_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_ZIP_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_ZIP_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ITERATOR_ZIP_KEYED_HELPER_TYPE".p(),
            instance_types::JS_ITERATOR_ZIP_KEYED_HELPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_MAP_KEY_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_KEY_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_MAP_KEY_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_MAP_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_MAP_VALUE_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SET_KEY_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_SET_KEY_VALUE_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SET_VALUE_ITERATOR_TYPE".p(),
            instance_types::JS_SET_VALUE_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_DISPOSABLE_STACK_BASE_TYPE".p(),
            instance_types::JS_DISPOSABLE_STACK_BASE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ASYNC_DISPOSABLE_STACK_TYPE".p(),
            instance_types::JS_ASYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SYNC_DISPOSABLE_STACK_TYPE".p(),
            instance_types::JS_SYNC_DISPOSABLE_STACK_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_GENERATOR_OBJECT_TYPE".p(),
            instance_types::JS_GENERATOR_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ASYNC_FUNCTION_OBJECT_TYPE".p(),
            instance_types::JS_ASYNC_FUNCTION_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ASYNC_GENERATOR_OBJECT_TYPE".p(),
            instance_types::JS_ASYNC_GENERATOR_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_MAP_TYPE".p(), instance_types::JS_MAP_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_SET_TYPE".p(), instance_types::JS_SET_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE".p(),
            instance_types::JS_OBJECT_WITH_EMBEDDER_SLOTS_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_PROMISE_TYPE".p(), instance_types::JS_PROMISE_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_WEAK_MAP_TYPE".p(), instance_types::JS_WEAK_MAP_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_WEAK_SET_TYPE".p(), instance_types::JS_WEAK_SET_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_ARGUMENTS_OBJECT_TYPE".p(),
            instance_types::JS_ARGUMENTS_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_ARRAY_TYPE".p(), instance_types::JS_ARRAY_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_ARRAY_ITERATOR_TYPE".p(),
            instance_types::JS_ARRAY_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ASYNC_FROM_SYNC_ITERATOR_TYPE".p(),
            instance_types::JS_ASYNC_FROM_SYNC_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_COLLATOR_TYPE".p(), instance_types::JS_COLLATOR_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_CONTEXT_EXTENSION_OBJECT_TYPE".p(),
            instance_types::JS_CONTEXT_EXTENSION_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_DATE_TYPE".p(), instance_types::JS_DATE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_DATE_TIME_FORMAT_TYPE".p(),
            instance_types::JS_DATE_TIME_FORMAT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_DISPLAY_NAMES_TYPE".p(),
            instance_types::JS_DISPLAY_NAMES_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_DURATION_FORMAT_TYPE".p(),
            instance_types::JS_DURATION_FORMAT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_ERROR_TYPE".p(), instance_types::JS_ERROR_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_EXTERNAL_OBJECT_TYPE".p(),
            instance_types::JS_EXTERNAL_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_FINALIZATION_REGISTRY_TYPE".p(),
            instance_types::JS_FINALIZATION_REGISTRY_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_LIST_FORMAT_TYPE".p(), instance_types::JS_LIST_FORMAT_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_LOCALE_TYPE".p(), instance_types::JS_LOCALE_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_MESSAGE_OBJECT_TYPE".p(),
            instance_types::JS_MESSAGE_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_NUMBER_FORMAT_TYPE".p(),
            instance_types::JS_NUMBER_FORMAT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_PLURAL_RULES_TYPE".p(), instance_types::JS_PLURAL_RULES_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_RAW_JSON_TYPE".p(), instance_types::JS_RAW_JSON_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_REG_EXP_TYPE".p(), instance_types::JS_REG_EXP_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_REG_EXP_STRING_ITERATOR_TYPE".p(),
            instance_types::JS_REG_EXP_STRING_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_RELATIVE_TIME_FORMAT_TYPE".p(),
            instance_types::JS_RELATIVE_TIME_FORMAT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_SEGMENT_ITERATOR_TYPE".p(),
            instance_types::JS_SEGMENT_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_SEGMENTER_TYPE".p(), instance_types::JS_SEGMENTER_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_SEGMENTS_TYPE".p(), instance_types::JS_SEGMENTS_TYPE as i32);
        self.dump_instance_type_data(stream, c"JS_SHADOW_REALM_TYPE".p(), instance_types::JS_SHADOW_REALM_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"JS_STRING_ITERATOR_TYPE".p(),
            instance_types::JS_STRING_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_DURATION_TYPE".p(),
            instance_types::JS_TEMPORAL_DURATION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_INSTANT_TYPE".p(),
            instance_types::JS_TEMPORAL_INSTANT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_PLAIN_DATE_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_DATE_TIME_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_MONTH_DAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_PLAIN_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_TIME_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE".p(),
            instance_types::JS_TEMPORAL_PLAIN_YEAR_MONTH_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TEMPORAL_ZONED_DATE_TIME_TYPE".p(),
            instance_types::JS_TEMPORAL_ZONED_DATE_TIME_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_V8_BREAK_ITERATOR_TYPE".p(),
            instance_types::JS_V8_BREAK_ITERATOR_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_VALID_ITERATOR_WRAPPER_TYPE".p(),
            instance_types::JS_VALID_ITERATOR_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"JS_WEAK_REF_TYPE".p(), instance_types::JS_WEAK_REF_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_CUSTOM_MAP_WRAPPER_TYPE".p(),
            instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_EXCEPTION_PACKAGE_TYPE".p(),
            instance_types::WASM_EXCEPTION_PACKAGE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_GLOBAL_OBJECT_TYPE".p(),
            instance_types::WASM_GLOBAL_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_INSTANCE_OBJECT_TYPE".p(),
            instance_types::WASM_INSTANCE_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_MEMORY_OBJECT_TYPE".p(),
            instance_types::WASM_MEMORY_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_MODULE_OBJECT_TYPE".p(),
            instance_types::WASM_MODULE_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_SUSPENDING_OBJECT_TYPE".p(),
            instance_types::WASM_SUSPENDING_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_TABLE_OBJECT_TYPE".p(),
            instance_types::WASM_TABLE_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(stream, c"WASM_TAG_OBJECT_TYPE".p(), instance_types::WASM_TAG_OBJECT_TYPE as i32);
        self.dump_instance_type_data(
            stream,
            c"WASM_VALUE_OBJECT_TYPE".p(),
            instance_types::WASM_VALUE_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BYTECODE_HANDLER".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_HANDLER as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FOR_TESTING".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FOR_TESTING_JS".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FOR_TESTING_JS as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BUILTIN".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BUILTIN as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REGEXP".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_FUNCTION as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_TO_CAPI_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_CAPI_FUNCTION as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_TO_JS_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_TO_JS_FUNCTION as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_TO_WASM_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_TO_WASM_FUNCTION as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"C_WASM_ENTRY".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::C_WASM_ENTRY as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"INTERPRETED_FUNCTION".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::INTERPRETED_FUNCTION as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BASELINE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BASELINE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAGLEV".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAGLEV as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"TURBOFAN_JS".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::TURBOFAN_JS as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASM_STACK_ENTRY".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASM_STACK_ENTRY as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ARRAY_DICTIONARY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ARRAY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ARRAY_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BOILERPLATE_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BOILERPLATE_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BOILERPLATE_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BYTECODE_ARRAY_CONSTANT_POOL_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"BYTECODE_ARRAY_HANDLER_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"COW_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::COW_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DEOPTIMIZATION_DATA_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DEPENDENT_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPENDENT_CODE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"DEPRECATED_DESCRIPTOR_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"EMBEDDED_OBJECT_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::EMBEDDED_OBJECT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ENUM_KEYS_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_KEYS_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"ENUM_INDICES_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::ENUM_INDICES_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_ENTRY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_HEADER_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_ENUM_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_LOAD_UNUSED_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_OTHER_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"GLOBAL_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"GLOBAL_PROPERTIES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::GLOBAL_PROPERTIES_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_ARRAY_BOILERPLATE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_COLLECTION_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_COLLECTION_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_OBJECT_BOILERPLATE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"JS_UNCOMPILED_FUNCTION_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_ABANDONED_PROTOTYPE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_DEPRECATED_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DEPRECATED_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_PROTOTYPE_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_PROTOTYPE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_PROTOTYPE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"MAP_STABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::MAP_STABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"NUMBER_STRING_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::NUMBER_STRING_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_DICTIONARY_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_ELEMENTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_ELEMENTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OBJECT_TO_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OBJECT_TO_CODE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OPTIMIZED_CODE_LITERALS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"OTHER_CONTEXT_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::OTHER_CONTEXT_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTOTYPE_DESCRIPTOR_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTOTYPE_PROPERTY_ARRAY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTOTYPE_PROPERTY_DICTIONARY_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"PROTOTYPE_USERS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::PROTOTYPE_USERS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"REGEXP_MULTIPLE_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"RELOC_INFO_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RELOC_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"RETAINED_MAPS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::RETAINED_MAPS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_LIST_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_LIST_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_INFOS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_INFOS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SERIALIZED_OBJECTS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SERIALIZED_OBJECTS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"STRING_SPLIT_CACHE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_SPLIT_CACHE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"SOURCE_POSITION_TABLE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"UNCOMPILED_SHARED_FUNCTION_INFO_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE as i32,
        );
        self.dump_instance_type_data(
            stream,
            c"WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE".p(),
            Self::FIRST_VIRTUAL_TYPE + VirtualInstanceType::WEAK_NEW_SPACE_OBJECT_TO_CODE_TYPE as i32,
        );
        print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\"END\":{}}}".p());
    }

    pub unsafe fn checkpoint_object_stats(&self) {
        let _lock_guard = rt::scoped(MutexGuard::new(OBJECT_STATS_MUTEX.p().pointer::<8>()));
        mem_copy(
            self.object_counts_last_time.p().cast(),
            self.object_counts.p().cast(),
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        mem_copy(
            self.object_sizes_last_time.p().cast(),
            self.object_sizes.p().cast(),
            size_of::<[usize; Self::OBJECT_STATS_COUNT as usize]>(),
        );
        self.clear_object_stats(false);
    }
}

// DCHECK_GT(size, 0);
pub unsafe fn log2_for_size(size: usize) -> i32 {
    (SIZET_SIZE * 8 - 1).wrapping_sub(count_leading_zeros_usize(size) as i32)
}

impl ObjectStats {
    pub unsafe fn histogram_index_from_size(&self, size: usize) -> i32 {
        if size == 0 {
            return 0;
        }
        log2_for_size(size)
            .wrapping_add(1)
            .wrapping_sub(Self::FIRST_BUCKET_SHIFT)
            .max(0)
            .min(Self::LAST_VALUE_BUCKET_INDEX)
    }

    pub unsafe fn record_object(&self, obj: TaggedHeapObject, type_: i32, size: usize) {
        if !V8_FLAGS.trace_gc_object_stats_all_objects.to_value() {
            return;
        }
        if obj.is_null() {
            return;
        }
        if obj.base.is_in_main_cage_base() {
            self.objects_main.emplace_back_with_arg::<ObjectStatsObjectData, Ptr<ObjectStatsObjectData>>(Ptr::to(
                &mut ObjectStatsObjectData {
                    address: V8HeapCompressionScheme::compress_object(obj.address()),
                    size,
                    type_,
                },
            ));
        } else if obj.base.is_in_trusted_cage_base() {
            self.objects_trusted.emplace_back_with_arg::<ObjectStatsObjectData, Ptr<ObjectStatsObjectData>>(Ptr::to(
                &mut ObjectStatsObjectData {
                    address: TrustedSpaceCompressionScheme::compress_object(obj.address()),
                    size,
                    type_,
                },
            ));
        } else {
            self.objects_code.emplace_back_with_arg::<ObjectStatsObjectData, Ptr<ObjectStatsObjectData>>(Ptr::to(
                &mut ObjectStatsObjectData {
                    address: ExternalCodeCompressionScheme::compress_object(obj.address()),
                    size,
                    type_,
                },
            ));
        }
    }

    pub unsafe fn record_object_stats(
        &self,
        obj: TaggedHeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        sbxcheck_le!(type_, instance_types::LAST_TYPE, c"type <= LAST_TYPE");
        let p = self.object_counts.p().cast::<usize>().offset(type_ as isize);
        *p.m() = (*p).wrapping_add(1);
        let p_2 = self.object_sizes.p().cast::<usize>().offset(type_ as isize);
        *p_2.m() = (*p_2).wrapping_add(size);
        let p_3 = self.size_histogram[0]
            .p()
            .offset(type_ as isize)
            .cast::<usize>()
            .offset(self.histogram_index_from_size(size) as isize);
        *p_3.m() = (*p_3).wrapping_add(1);
        let p_4 = self.over_allocated.p().cast::<usize>().offset(type_ as isize);
        *p_4.m() = (*p_4).wrapping_add(over_allocated);
        let p_5 = self.over_allocated_histogram[0]
            .p()
            .offset(type_ as isize)
            .cast::<usize>()
            .offset(self.histogram_index_from_size(size) as isize);
        *p_5.m() = (*p_5).wrapping_add(1);
        self.record_object(obj, type_ as i32, size);
    }

    pub unsafe fn record_virtual_object_stats(
        &self,
        obj: TaggedHeapObject,
        type_enum: VirtualInstanceType,
        size: usize,
        over_allocated: usize,
    ) {
        rt::dcheck!(type_enum as i32 <= VirtualInstanceType::LAST_VIRTUAL_TYPE as i32);
        let type_ = Self::FIRST_VIRTUAL_TYPE.wrapping_add(type_enum as i32);
        let p = self.object_counts.p().cast::<usize>().offset(type_ as isize);
        *p.m() = (*p).wrapping_add(1);
        let p_2 = self.object_sizes.p().cast::<usize>().offset(type_ as isize);
        *p_2.m() = (*p_2).wrapping_add(size);
        let p_3 = self.size_histogram[0]
            .p()
            .offset(type_ as isize)
            .cast::<usize>()
            .offset(self.histogram_index_from_size(size) as isize);
        *p_3.m() = (*p_3).wrapping_add(1);
        let p_4 = self.over_allocated.p().cast::<usize>().offset(type_ as isize);
        *p_4.m() = (*p_4).wrapping_add(over_allocated);
        let p_5 = self.over_allocated_histogram[0]
            .p()
            .offset(type_ as isize)
            .cast::<usize>()
            .offset(self.histogram_index_from_size(size) as isize);
        *p_5.m() = (*p_5).wrapping_add(1);
        self.record_object(obj, type_, size);
    }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap().isolate() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStatsCollectorImpl {
    pub heap: Ptr<Heap>,
    pub stats: Ptr<ObjectStats>,
    pub marking_state: Ptr<NonAtomicMarkingState>,
    pub virtual_objects: UnorderedSetKeyEqualSafe,
    pub external_resources: UnorderedSetUsize,
    pub field_stats_collector: FieldStatsCollector,
}

impl ObjectStatsCollectorImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.field_stats_collector.destroy();
        self.external_resources.destroy();
        self.virtual_objects.destroy();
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
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Phase2 as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ObjectStatsCollectorImpl {
    pub const NUMBER_OF_PHASES: i32 = ObjectStatsCollectorImplPhase::Phase2 as i32 + 1;

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.heap.isolate() }
}

impl rt::Destroy for ObjectStatsCollectorImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectStatsCollectorImpl) { ObjectStatsCollectorImpl::destroy(&*this) }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, stats: Ptr<ObjectStats>) {
        self.m().heap = heap;
        self.m().stats = stats;
        self.m().marking_state = heap.non_atomic_marking_state();
        self.m().virtual_objects = UnorderedSetKeyEqualSafe::new();
        self.m().external_resources = UnorderedSetUsize::new();
        self.m().field_stats_collector = FieldStatsCollector::new(
            self.heap,
            stats.tagged_fields_count.p(),
            stats.embedder_fields_count.p(),
            stats.inobject_smi_fields_count.p(),
            stats.boxed_double_fields_count.p(),
            stats.string_data_count.p(),
            stats.raw_fields_count.p(),
        );
    }

    /// Blocklist for objects that should not be recorded using
    /// VirtualObjectStats and record_simple_virtual_object_stats. For recording those
    /// objects dispatch to the low level ObjectStats::record_object_stats manually.
    pub unsafe fn should_record_object(&self, obj: TaggedHeapObject, check_cow_array: CowMode) -> bool {
        if is_fixed_array_exact_heap_object(obj) {
            let fixed_array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(obj);
            let cow_check =
                matches!(check_cow_array, CowMode::IgnoreCow) || !self.is_cow_array(Tagged::from_tagged(fixed_array));
            return self.can_record_fixed_array(Tagged::from_tagged(fixed_array)) && cow_check;
        }
        if obj.base.safe_equals(ReadOnlyRoots::from_heap(self.heap).empty_property_array().base.base.base) {
            return false;
        }
        true
    }

    /// For HashTable it is possible to compute over allocated memory.
    pub unsafe fn record_hash_table_virtual_object_stats<Dictionary: Copy, const N: i32>(
        &self,
        parent: TaggedHeapObject,
        hash_table: Tagged<Dictionary>,
        type_: VirtualInstanceType,
    ) {
        let over_allocated = hash_table
            .arrow()
            .cast::<HashTableBase>()
            .capacity()
            .wrapping_sub(
                hash_table
                    .arrow()
                    .cast::<HashTableBase>()
                    .number_of_elements()
                    .wrapping_add(hash_table.arrow().cast::<HashTableBase>().number_of_deleted_elements()),
            )
            .wrapping_mul(N as u32)
            .wrapping_mul(TAGGED_SIZE as u32) as usize;
        self.record_virtual_object_stats(
            parent,
            hash_table.base,
            type_,
            hash_table.arrow().cast::<HeapObject>().size() as usize,
            over_allocated,
            CowMode::CheckCow,
        );
    }

    /// Gets size from |ob| and assumes no over allocating.
    pub unsafe fn record_simple_virtual_object_stats(
        &self,
        parent: TaggedHeapObject,
        obj: TaggedHeapObject,
        type_: VirtualInstanceType,
    ) -> bool {
        self.record_virtual_object_stats(
            parent,
            obj,
            type_,
            obj.size() as usize,
            ObjectStats::NO_OVER_ALLOCATION,
            CowMode::CheckCow,
        )
    }

    /// Records space wasted for property details and value (field type) slots
    /// in DescriptorArrays.
    pub unsafe fn record_potential_descriptor_array_savings_stats(&self, obj: Tagged<DescriptorArray>) {
        // The caller ensures that these stats were not recorded for this object yet.

        let mut wasted_value_slots_count = obj.number_of_slack_descriptors() as i32;
        let range = InternalIndexRange::new(obj.number_of_descriptors() as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                if !obj.is_initialized_descriptor(i) {
                    // This is a half-initialized DescriptorArray, don't read from it.
                    return;
                }
                let details = obj.get_details(i);
                if !matches!(details.location(), PropertyLocation::Field) {
                    break 'next;
                }
                let field_type = obj.get_field_type(i);
                if is_any(field_type) {
                    wasted_value_slots_count = wasted_value_slots_count.wrapping_add(1);
                }
            }
            begin.inc();
        }
        if wasted_value_slots_count == 0 {
            return;
        }
        let wasted_value_slots_size = wasted_value_slots_count.wrapping_mul(TAGGED_SIZE);
        self.stats.record_virtual_object_stats(
            obj.base,
            VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_VALUES_TYPE,
            wasted_value_slots_size as usize,
            ObjectStats::NO_OVER_ALLOCATION,
        );
        // It should be possible to pack PropertyDetails into one byte.
        let wasted_details_space = obj.number_of_all_descriptors() as i32 * (TAGGED_SIZE - 1);
        self.stats.record_virtual_object_stats(
            obj.base,
            VirtualInstanceType::WASTED_DESCRIPTOR_ARRAY_DETAILS_TYPE,
            wasted_details_space as usize,
            ObjectStats::NO_OVER_ALLOCATION,
        );
    }

    pub unsafe fn record_virtual_object_stats(
        &self,
        parent: TaggedHeapObject,
        obj: TaggedHeapObject,
        type_: VirtualInstanceType,
        size: usize,
        over_allocated: usize,
        check_cow_array: CowMode,
    ) -> bool {
        check_lt!(over_allocated, size, c"over_allocated < size");
        if !self.same_liveness(parent, obj) || !self.should_record_object(obj, check_cow_array) {
            return false;
        }
        if eq_hash_const_iterator(self.virtual_objects.find_mut(obj.p()), self.virtual_objects.end_mut()) {
            self.virtual_objects.insert_copy(obj.p());
            self.stats.record_virtual_object_stats(obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn record_external_resource_stats(&self, resource: usize, type_: VirtualInstanceType, size: usize) {
        if eq_hash_const_iterator(self.external_resources.find_mut(resource.p()), self.external_resources.end_mut()) {
            self.external_resources.insert_copy(resource.p());
            self.stats.record_virtual_object_stats(TaggedHeapObject::new(), type_, size, 0);
        }
    }

    /// Details.
    pub unsafe fn record_virtual_allocation_site_details(&self, site: Tagged<AllocationSite>) {
        if !site.points_to_literal() {
            return;
        }
        let boilerplate = site.boilerplate();
        if is_js_array_heap_object(boilerplate.base) {
            self.record_simple_virtual_object_stats(
                site.base,
                boilerplate.base,
                VirtualInstanceType::JS_ARRAY_BOILERPLATE_TYPE,
            );
            // Array boilerplates cannot have properties.
        } else {
            self.record_virtual_object_stats(
                site.base,
                boilerplate.base,
                VirtualInstanceType::JS_OBJECT_BOILERPLATE_TYPE,
                boilerplate.size() as usize,
                ObjectStats::NO_OVER_ALLOCATION,
                CowMode::CheckCow,
            );
            if boilerplate.has_fast_properties() {
                // We'll mis-classify the empty_property_array here. Given that there is a
                // single instance, this is negligible.
                let properties = boilerplate.property_array();
                self.record_simple_virtual_object_stats(
                    site.base,
                    properties.base,
                    VirtualInstanceType::BOILERPLATE_PROPERTY_ARRAY_TYPE,
                );
            } else {
                let properties = boilerplate.property_dictionary();
                self.record_simple_virtual_object_stats(
                    site.base,
                    properties.base,
                    VirtualInstanceType::BOILERPLATE_PROPERTY_DICTIONARY_TYPE,
                );
            }
        }
        let elements = boilerplate.elements();
        self.record_simple_virtual_object_stats(
            site.base,
            elements.base,
            VirtualInstanceType::BOILERPLATE_ELEMENTS_TYPE,
        );
    }

    pub unsafe fn record_virtual_function_template_info_details(&self, fti: Tagged<FunctionTemplateInfo>) {
        // named_property_handler and indexed_property_handler are recorded as
        // INTERCEPTOR_INFO_TYPE.
        if !is_undefined(fti.get_instance_call_handler().base) {
            self.record_simple_virtual_object_stats(
                fti.base,
                cast::<FunctionTemplateInfo, Union<Undefined, FunctionTemplateInfo>, _, Tagged<FunctionTemplateInfo>>(
                    fti.get_instance_call_handler(),
                )
                .base,
                VirtualInstanceType::FUNCTION_TEMPLATE_INFO_ENTRIES_TYPE,
            );
        }
    }

    pub unsafe fn record_virtual_js_global_object_details(&self, object: Tagged<JSGlobalObject>) {
        // Properties.
        let properties = object.global_dictionary(ACQUIRE_LOAD);
        self.record_hash_table_virtual_object_stats::<_, { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE }>(object.base, properties, VirtualInstanceType::GLOBAL_PROPERTIES_TYPE);
        // Elements.
        let elements = object.elements();
        self.record_simple_virtual_object_stats(object.base, elements.base, VirtualInstanceType::GLOBAL_ELEMENTS_TYPE);
    }

    pub unsafe fn record_virtual_js_object_details(&self, object: Tagged<JSObject>) {
        // JSGlobalObject is recorded separately.
        if is_js_global_object_heap_object(object.base) {
            return;
        }
        // Uncompiled JSFunction has a separate type.
        if is_js_function_heap_object(object.base)
            && !cast::<JSFunction, JSObject, _, Tagged<JSFunction>>(object)
                .is_compiled(IsolateForSandbox::from_isolate(self.isolate()))
        {
            self.record_simple_virtual_object_stats(
                TaggedHeapObject::new(),
                object.base,
                VirtualInstanceType::JS_UNCOMPILED_FUNCTION_TYPE,
            );
        }
        // Properties.
        if object.has_fast_properties() {
            let properties = object.property_array();
            if properties.base.base.ne(ReadOnlyRoots::from_heap(self.heap).empty_property_array().base.base.base) {
                let over_allocated = object.map().unused_property_fields().wrapping_mul(TAGGED_SIZE) as usize;
                self.record_virtual_object_stats(
                    object.base,
                    properties.base,
                    if object.map().is_prototype_map() {
                        VirtualInstanceType::PROTOTYPE_PROPERTY_ARRAY_TYPE
                    } else {
                        VirtualInstanceType::OBJECT_PROPERTY_ARRAY_TYPE
                    },
                    properties.size() as usize,
                    over_allocated,
                    CowMode::CheckCow,
                );
            }
        } else {
            let properties = object.property_dictionary();
            self.record_hash_table_virtual_object_stats::<_, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }>(object.base, properties, if object.map().is_prototype_map() { VirtualInstanceType::PROTOTYPE_PROPERTY_DICTIONARY_TYPE } else { VirtualInstanceType::OBJECT_PROPERTY_DICTIONARY_TYPE });
        }
        // Elements.
        let elements = object.elements();
        if object.has_dictionary_elements() {
            self.record_hash_table_virtual_object_stats::<_, { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE }>(object.base, cast::<NumberDictionary, FixedArrayBase, _, Tagged<NumberDictionary>>(elements), if is_js_array_heap_object(object.base) { VirtualInstanceType::ARRAY_DICTIONARY_ELEMENTS_TYPE } else { VirtualInstanceType::OBJECT_DICTIONARY_ELEMENTS_TYPE });
        } else if is_js_array_heap_object(object.base) {
            if elements.base.base.ne(ReadOnlyRoots::from_heap(self.heap).empty_fixed_array().base.base.base) {
                let elements_object_size = *Ptr::to(&mut elements.safe_size()).value_move();
                let elements_len = *Ptr::to(&mut elements.ulength()).value_move();
                rt::dcheck!(elements_object_size >= FixedArrayBase::HEADER_SIZE);
                let element_size =
                    rt::div(elements_object_size.wrapping_sub(FixedArrayBase::HEADER_SIZE), elements_len) as usize;
                let length: u32 = rt::f64_to_u32(Object::number_value(
                    cast::<JSArray, JSObject, _, Tagged<JSArray>>(object).length(),
                ));
                rt::dcheck!(elements_len >= length);
                let over_allocated = elements_len.wrapping_sub(length) as usize * element_size;
                self.record_virtual_object_stats(
                    object.base,
                    elements.base,
                    VirtualInstanceType::ARRAY_ELEMENTS_TYPE,
                    elements.size() as usize,
                    over_allocated,
                    CowMode::CheckCow,
                );
            }
        } else {
            self.record_simple_virtual_object_stats(
                object.base,
                elements.base,
                VirtualInstanceType::OBJECT_ELEMENTS_TYPE,
            );
        }
        // JSCollections.
        if is_js_collection(object.base) {
            let maybe_table = cast::<JSCollection, JSObject, _, Tagged<JSCollection>>(object).table();
            if !is_undefined_object(maybe_table) {
                rt::dcheck!(is_fixed_array(maybe_table));
                // TODO(bmeurer): Properly compute over-allocation here.
                self.record_simple_virtual_object_stats(
                    object.base,
                    cast::<HeapObject, Object, _, _>(maybe_table),
                    VirtualInstanceType::JS_COLLECTION_TABLE_TYPE,
                );
            }
        }
    }
}

pub unsafe fn get_feedback_slot_type(
    maybe_obj: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    kind: FeedbackSlotKind,
    isolate: Ptr<Isolate>,
) -> VirtualInstanceType {
    if maybe_obj.is_cleared_weak() {
        return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE;
    }
    let obj = maybe_obj.get_heap_object_or_smi();
    match kind {
        FeedbackSlotKind::Call => {
            if obj.eq(isolate.factory().uninitialized_symbol().deref().base.base) {
                return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_UNUSED_TYPE;
            }
            VirtualInstanceType::FEEDBACK_VECTOR_SLOT_CALL_TYPE
        }
        FeedbackSlotKind::LoadProperty
        | FeedbackSlotKind::LoadGlobalInsideTypeof
        | FeedbackSlotKind::LoadGlobalNotInsideTypeof
        | FeedbackSlotKind::LoadKeyed
        | FeedbackSlotKind::HasKeyed => {
            if obj.eq(isolate.factory().uninitialized_symbol().deref().base.base) {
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
            if obj.eq(isolate.factory().uninitialized_symbol().deref().base.base) {
                return VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_UNUSED_TYPE;
            }
            VirtualInstanceType::FEEDBACK_VECTOR_SLOT_STORE_TYPE
        }
        FeedbackSlotKind::BinaryOp | FeedbackSlotKind::CompareOp => VirtualInstanceType::FEEDBACK_VECTOR_SLOT_ENUM_TYPE,
        _ => VirtualInstanceType::FEEDBACK_VECTOR_SLOT_OTHER_TYPE,
    }
}

impl ObjectStatsCollectorImpl {
    pub unsafe fn record_virtual_feedback_vector_details(&self, vector: Tagged<FeedbackVector>) {
        if ne_hash_const_iterator(self.virtual_objects.find_mut(vector.base.p()), self.virtual_objects.end_mut()) {
            return;
        }
        // Manually insert the feedback vector into the virtual object list, since
        // we're logging its component parts separately.
        self.virtual_objects.insert_copy(vector.base.p());
        let mut calculated_size: usize = 0;
        // Log the feedback vector's header (fixed fields).
        let header_size = vector.slots_start().address().wrapping_sub(vector.base.address());
        self.stats.record_virtual_object_stats(
            vector.base,
            VirtualInstanceType::FEEDBACK_VECTOR_HEADER_TYPE,
            header_size,
            ObjectStats::NO_OVER_ALLOCATION,
        );
        calculated_size = calculated_size.wrapping_add(header_size);
        // Iterate over the feedback slots and log each one.
        if !vector.shared_function_info().has_feedback_metadata() {
            return;
        }
        let no_gc = DisallowGarbageCollection::new();
        let it = FeedbackMetadataIterator::new_tagged(vector.metadata(), no_gc);
        while it.has_next() {
            let slot = it.next();
            // Log the entry (or entries) taken up by this slot.
            let slot_size = it.entry_size().wrapping_mul(TAGGED_SIZE) as usize;
            self.stats.record_virtual_object_stats(
                vector.base,
                get_feedback_slot_type(vector.get(slot), it.kind(), self.heap.isolate()),
                slot_size,
                ObjectStats::NO_OVER_ALLOCATION,
            );
            calculated_size = calculated_size.wrapping_add(slot_size);
            // Log the monomorphic/polymorphic helper objects that this slot owns.
            let mut i: i32 = 0;
            while i < it.entry_size() {
                let raw_object = vector.get(slot.with_offset(i));
                let mut object = TaggedHeapObject::new();
                if raw_object.get_heap_object_with_result_weak(object.p()) {
                    if is_cell_heap_object(object) || is_weak_fixed_array_heap_object(object) {
                        self.record_simple_virtual_object_stats(
                            vector.base,
                            object,
                            VirtualInstanceType::FEEDBACK_VECTOR_ENTRY_TYPE,
                        );
                    }
                }
                i += 1;
            }
        }
        check_eq_3!(calculated_size, vector.size(), c"calculated_size == vector->Size()");
    }

    pub unsafe fn record_virtual_fixed_array_details(&self, array: Tagged<FixedArray>) {
        if self.is_cow_array(Tagged::from_tagged(array)) {
            self.record_virtual_object_stats(
                TaggedHeapObject::new(),
                array.base,
                VirtualInstanceType::COW_ARRAY_TYPE,
                array.size() as usize,
                ObjectStats::NO_OVER_ALLOCATION,
                CowMode::IgnoreCow,
            );
        }
    }

    pub unsafe fn collect_statistics(
        &self,
        obj: TaggedHeapObject,
        phase: ObjectStatsCollectorImplPhase,
        collect_field_stats: CollectFieldStats,
    ) {
        let map = obj.map();
        let instance_type = map.instance_type();
        rt::check!(
            !is_trusted_object(instance_type) || outside_sandbox_or_in_readonly_space(obj),
            v8_fatal,
            c"InstanceTypeChecker::IsTrustedObject(instance_type) implies OutsideSandboxOrInReadonlySpace(obj)"
        );
        match phase {
            ObjectStatsCollectorImplPhase::Phase0 => {
                if is_allocation_site(instance_type) {
                    self.record_virtual_allocation_site_details(cast::<AllocationSite, HeapObject, _, _>(obj));
                }
            }
            ObjectStatsCollectorImplPhase::Phase1 => {
                if is_feedback_vector(instance_type) {
                    self.record_virtual_feedback_vector_details(cast::<FeedbackVector, HeapObject, _, _>(obj));
                } else if is_map(instance_type) {
                    self.record_virtual_map_details(cast::<Map, HeapObject, _, _>(obj));
                } else if is_bytecode_array(instance_type) {
                    self.record_virtual_bytecode_array_details(trusted_cast::<BytecodeArray, HeapObject, _, _>(obj));
                } else if is_instruction_stream(instance_type) {
                    self.record_virtual_code_details(trusted_cast::<InstructionStream, HeapObject, _, _>(obj));
                } else if is_function_template_info(instance_type) {
                    self.record_virtual_function_template_info_details(cast::<FunctionTemplateInfo, HeapObject, _, _>(
                        obj,
                    ));
                } else if is_js_global_object(instance_type) {
                    self.record_virtual_js_global_object_details(cast::<JSGlobalObject, HeapObject, _, _>(obj));
                } else if is_js_object(instance_type) {
                    // This phase needs to come after record_virtual_allocation_site_details
                    // to properly split among boilerplates.
                    self.record_virtual_js_object_details(cast::<JSObject, HeapObject, _, _>(obj));
                } else if is_shared_function_info(instance_type) {
                    self.record_virtual_shared_function_info_details(cast::<SharedFunctionInfo, HeapObject, _, _>(obj));
                } else if is_context(instance_type) {
                    self.record_virtual_context(cast::<Context, HeapObject, _, _>(obj));
                } else if is_script(instance_type) {
                    self.record_virtual_script_details(cast::<Script, HeapObject, _, _>(obj));
                } else if is_array_boilerplate_description(instance_type) {
                    self.record_virtual_array_boilerplate_description(cast::<
                        ArrayBoilerplateDescription,
                        HeapObject,
                        _,
                        _,
                    >(obj));
                } else if is_fixed_array_exact(instance_type) {
                    // Has to go last as it triggers too eagerly.
                    self.record_virtual_fixed_array_details(cast::<FixedArray, HeapObject, _, _>(obj));
                }
            }
            ObjectStatsCollectorImplPhase::Phase2 => {
                let mut over_allocated = ObjectStats::NO_OVER_ALLOCATION;
                if is_external_string(instance_type) {
                    // This has to be in Phase2 to avoid conflicting with recording Script
                    // sources. We still want to run record_object_stats after though.
                    self.record_virtual_external_string_details(cast::<ExternalString, HeapObject, _, _>(obj));
                } else if is_js_object(instance_type) {
                    over_allocated = map.instance_size().wrapping_sub(map.used_instance_size()) as usize;
                }
                let recorded = self.record_object_stats(obj, instance_type, obj.size() as usize, over_allocated);
                if recorded && is_descriptor_array(instance_type) {
                    // This DescriptorArray has just been recorded, append stats about
                    // potentially wasted memory in the object.
                    self.record_potential_descriptor_array_savings_stats(cast::<DescriptorArray, HeapObject, _, _>(
                        obj,
                    ));
                }
                if matches!(collect_field_stats, CollectFieldStats::Yes) {
                    self.field_stats_collector.record_stats(obj);
                }
            }
        }
    }

    pub unsafe fn collect_global_statistics(&self) {
        // FixedArray.
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.serialized_objects(),
            VirtualInstanceType::SERIALIZED_OBJECTS_TYPE,
        );
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.smi_string_cache().base,
            VirtualInstanceType::NUMBER_STRING_CACHE_TYPE,
        );
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.double_string_cache().base,
            VirtualInstanceType::NUMBER_STRING_CACHE_TYPE,
        );
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.string_split_cache().base,
            VirtualInstanceType::STRING_SPLIT_CACHE_TYPE,
        );
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.regexp_split_cache().base,
            VirtualInstanceType::STRING_SPLIT_CACHE_TYPE,
        );
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            self.heap.regexp_multiple_cache().base,
            VirtualInstanceType::REGEXP_MULTIPLE_CACHE_TYPE,
        );
        // WeakArrayList.
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            cast::<WeakArrayList, WeakArrayList, _, Tagged<WeakArrayList>>(self.heap.script_list()).base,
            VirtualInstanceType::SCRIPT_LIST_TYPE,
        );
    }

    pub unsafe fn record_object_stats(
        &self,
        obj: TaggedHeapObject,
        type_: InstanceType,
        size: usize,
        over_allocated: usize,
    ) -> bool {
        if eq_hash_const_iterator(self.virtual_objects.find_mut(obj.p()), self.virtual_objects.end_mut()) {
            self.stats.record_object_stats(obj, type_, size, over_allocated);
            return true;
        }
        false
    }

    pub unsafe fn can_record_fixed_array(&self, array: Tagged<FixedArrayBase>) -> bool {
        let roots = ReadOnlyRoots::from_heap(self.heap);
        array.base.base.ne(roots.empty_fixed_array().base.base.base)
            && array.base.base.ne(roots.empty_slow_element_dictionary().base.base.base)
            && array.base.base.ne(roots.empty_property_dictionary().base.base.base)
    }

    pub unsafe fn is_cow_array(&self, array: Tagged<FixedArrayBase>) -> bool {
        array.map().base.base.eq(ReadOnlyRoots::from_heap(self.heap).fixed_cow_array_map().base.base.base)
    }

    pub unsafe fn same_liveness(&self, obj1: TaggedHeapObject, obj2: TaggedHeapObject) -> bool {
        if obj1.is_null() || obj2.is_null() {
            return true;
        }
        let obj1_marked =
            MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(self.heap, self.marking_state, obj1);
        let obj2_marked =
            MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(self.heap, self.marking_state, obj2);
        obj1_marked == obj2_marked
    }

    pub unsafe fn record_virtual_map_details(&self, map: Tagged<Map>) {
        // TODO(mlippautz): map->dependent_code(): DEPENDENT_CODE_TYPE.

        // For Map we want to distinguish between various different states
        // to get a better picture of what's going on in MapSpace. This
        // method computes the virtual instance type to use for a given map,
        // using MAP_TYPE for regular maps that aren't special in any way.
        if map.is_prototype_map() {
            if map.is_dictionary_map() {
                self.record_simple_virtual_object_stats(
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_PROTOTYPE_DICTIONARY_TYPE,
                );
            } else if map.is_abandoned_prototype_map() {
                self.record_simple_virtual_object_stats(
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_ABANDONED_PROTOTYPE_TYPE,
                );
            } else {
                self.record_simple_virtual_object_stats(
                    TaggedHeapObject::new(),
                    map.base,
                    VirtualInstanceType::MAP_PROTOTYPE_TYPE,
                );
            }
        } else if map.is_deprecated() {
            self.record_simple_virtual_object_stats(
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_DEPRECATED_TYPE,
            );
        } else if map.is_dictionary_map() {
            self.record_simple_virtual_object_stats(
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_DICTIONARY_TYPE,
            );
        } else if map.is_stable() {
            self.record_simple_virtual_object_stats(
                TaggedHeapObject::new(),
                map.base,
                VirtualInstanceType::MAP_STABLE_TYPE,
            );
        } else {
            // This will be logged as MAP_TYPE in Phase2.
        }
        // V8_ENABLE_WEBASSEMBLY
        let mut array = <Tagged<DescriptorArray>>::new();
        if map.owns_descriptors() && !is_any_wasm_object_map(map) && {
            array = map.instance_descriptors();
            let object = array.base.base.p();
            let a = ReadOnlyRoots::from_heap(self.heap).empty_descriptor_array().base.base.base;
            (*object).ne(a)
        } {
            // Generally DescriptorArrays have their own instance type already
            // (DESCRIPTOR_ARRAY_TYPE), but we'd like to be able to tell which
            // of those are for (abandoned) prototypes, and which of those are
            // owned by deprecated maps.
            let mut recorded = false;
            if map.is_prototype_map() {
                recorded = self.record_simple_virtual_object_stats(
                    map.base,
                    array.base,
                    VirtualInstanceType::PROTOTYPE_DESCRIPTOR_ARRAY_TYPE,
                );
            } else if map.is_deprecated() {
                recorded = self.record_simple_virtual_object_stats(
                    map.base,
                    array.base,
                    VirtualInstanceType::DEPRECATED_DESCRIPTOR_ARRAY_TYPE,
                );
            }
            if recorded {
                // This DescriptorArray has just been recorded, append stats about
                // potentially wasted memory in the object.
                self.record_potential_descriptor_array_savings_stats(array);
            }
            let enum_cache = array.enum_cache();
            self.record_simple_virtual_object_stats(
                array.base,
                enum_cache.keys().base,
                VirtualInstanceType::ENUM_KEYS_CACHE_TYPE,
            );
            self.record_simple_virtual_object_stats(
                array.base,
                enum_cache.indices().base,
                VirtualInstanceType::ENUM_INDICES_CACHE_TYPE,
            );
        }
        if map.is_prototype_map() {
            let mut prototype_info = <Tagged<PrototypeInfo>>::new();
            if map.try_get_prototype_info(prototype_info.p()) {
                let users = prototype_info.prototype_users().base;
                if is_weak_fixed_array(users) {
                    self.record_simple_virtual_object_stats(
                        map.base,
                        cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(users).base,
                        VirtualInstanceType::PROTOTYPE_USERS_TYPE,
                    );
                }
            }
        }
    }

    pub unsafe fn record_virtual_script_details(&self, script: Tagged<Script>) {
        self.record_simple_virtual_object_stats(
            script.base,
            script.infos().base,
            VirtualInstanceType::SCRIPT_INFOS_TYPE,
        );
        // Log the size of external source code.
        let raw_source = TaggedObject::from_tagged_impl(script.source().base.base);
        if heap_object::is_external_string(raw_source) {
            // The contents of external strings aren't on the heap, so we have to record
            // them manually. The on-heap String object is recorded independently in
            // the normal pass.
            let string = cast::<ExternalString, Object, _, Tagged<ExternalString>>(raw_source);
            let resource = string.resource(self.isolate()).raw() as usize;
            let off_heap_size = string.external_payload_size() as usize;
            self.record_external_resource_stats(
                resource,
                if string.is_one_byte_representation() {
                    VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    VirtualInstanceType::SCRIPT_SOURCE_EXTERNAL_TWO_BYTE_TYPE
                },
                off_heap_size,
            );
        } else if is_string(raw_source) {
            let source = cast::<String, Object, _, Tagged<String>>(raw_source);
            self.record_simple_virtual_object_stats(
                script.base,
                source.base,
                if source.is_one_byte_representation() {
                    VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_ONE_BYTE_TYPE
                } else {
                    VirtualInstanceType::SCRIPT_SOURCE_NON_EXTERNAL_TWO_BYTE_TYPE
                },
            );
        }
    }

    pub unsafe fn record_virtual_external_string_details(&self, string: Tagged<ExternalString>) {
        // Track the external string resource size in a separate category.

        let resource = string.resource(self.isolate()).raw() as usize;
        let off_heap_size = string.external_payload_size() as usize;
        self.record_external_resource_stats(
            resource,
            if string.is_one_byte_representation() {
                VirtualInstanceType::STRING_EXTERNAL_RESOURCE_ONE_BYTE_TYPE
            } else {
                VirtualInstanceType::STRING_EXTERNAL_RESOURCE_TWO_BYTE_TYPE
            },
            off_heap_size,
        );
    }

    pub unsafe fn record_virtual_shared_function_info_details(&self, info: Tagged<SharedFunctionInfo>) {
        // Uncompiled SharedFunctionInfo gets its own category.
        if !info.is_compiled() {
            self.record_simple_virtual_object_stats(
                TaggedHeapObject::new(),
                info.base,
                VirtualInstanceType::UNCOMPILED_SHARED_FUNCTION_INFO_TYPE,
            );
        }
    }

    pub unsafe fn record_virtual_array_boilerplate_description(
        &self,
        description: Tagged<ArrayBoilerplateDescription>,
    ) {
        self.record_virtual_objects_for_constant_pool_or_embedded_objects(
            description.base,
            description.constant_elements().base,
            VirtualInstanceType::ARRAY_BOILERPLATE_DESCRIPTION_ELEMENTS_TYPE,
        );
    }

    /// Specific recursion into constant pool or embedded code objects. Records
    /// FixedArrays and Tuple2.
    pub unsafe fn record_virtual_objects_for_constant_pool_or_embedded_objects(
        &self,
        parent: TaggedHeapObject,
        object: TaggedHeapObject,
        type_: VirtualInstanceType,
    ) {
        if is_inaccessible(object) {
            return;
        }
        if !self.record_simple_virtual_object_stats(parent, object, type_) {
            return;
        }
        if is_fixed_array_exact_heap_object(object) {
            let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(object);
            let array_len = *Ptr::to(&mut array.ulength()).value_move();
            for i in 0..array_len {
                let entry = array.get(i);
                if !is_heap_object(entry) {
                    continue;
                }
                self.record_virtual_objects_for_constant_pool_or_embedded_objects(
                    array.base,
                    cast::<HeapObject, Object, _, _>(entry),
                    type_,
                );
            }
        }
    }

    pub unsafe fn record_virtual_bytecode_array_details(&self, bytecode: Tagged<BytecodeArray>) {
        self.record_simple_virtual_object_stats(
            bytecode.base,
            bytecode.constant_pool().base,
            VirtualInstanceType::BYTECODE_ARRAY_CONSTANT_POOL_TYPE,
        );
        // FixedArrays on constant pool are used for holding descriptor information.
        // They are shared with optimized code.
        let constant_pool = bytecode.constant_pool();
        let constant_pool_len = *Ptr::to(&mut constant_pool.ulength()).value_move();
        for i in 0..constant_pool_len {
            let entry = constant_pool.get(i);
            if heap_object::is_fixed_array_exact(entry) {
                self.record_virtual_objects_for_constant_pool_or_embedded_objects(
                    constant_pool.base,
                    cast::<HeapObject, Object, _, _>(entry),
                    VirtualInstanceType::EMBEDDED_OBJECT_TYPE,
                );
            }
        }
        self.record_simple_virtual_object_stats(
            bytecode.base,
            bytecode.handler_table().base,
            VirtualInstanceType::BYTECODE_ARRAY_HANDLER_TABLE_TYPE,
        );
        if bytecode.has_source_position_table() {
            self.record_simple_virtual_object_stats(
                bytecode.base,
                bytecode.source_position_table().base,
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
    pub unsafe fn record_virtual_code_details(&self, istream: Tagged<InstructionStream>) {
        let mut code = <Tagged<Code>>::new();
        if !istream.try_get_code(code.p(), ACQUIRE_LOAD) {
            return;
        }
        self.record_simple_virtual_object_stats(
            TaggedHeapObject::new(),
            istream.base,
            code_kind_to_virtual_instance_type(code.kind()),
        );
        self.record_simple_virtual_object_stats(
            istream.base,
            istream.relocation_info().base,
            VirtualInstanceType::RELOC_INFO_TYPE,
        );
        if code_kind_is_optimized_js_function(code.kind()) {
            let source_position_table = TaggedObject::from_tagged_impl(code.source_position_table().base.base);
            if is_heap_object(source_position_table) {
                self.record_simple_virtual_object_stats(
                    istream.base,
                    cast::<HeapObject, Object, _, _>(source_position_table),
                    VirtualInstanceType::SOURCE_POSITION_TABLE_TYPE,
                );
            }
            self.record_simple_virtual_object_stats(
                istream.base,
                code.deoptimization_data().base,
                VirtualInstanceType::DEOPTIMIZATION_DATA_TYPE,
            );
            let input_data = code.deoptimization_data();
            if *Ptr::to(&mut TrustedFixedArrayBase::ulength(&input_data)).value_move() > 0 {
                self.record_simple_virtual_object_stats(
                    code.deoptimization_data().base,
                    input_data.literal_array().base,
                    VirtualInstanceType::OPTIMIZED_CODE_LITERALS_TYPE,
                );
            }
        }
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        rt::local!(it = RelocIterator::construct_with_code(code, mode_mask));
        while !it.done() {
            'next: {
                // DCHECK(RelocInfo::is_embedded_object_mode(it.rinfo()->rmode()));
                let target = it.rinfo().target_object();
                if is_inaccessible(target) {
                    break 'next;
                }
                if is_fixed_array_exact_heap_object(target) {
                    self.record_virtual_objects_for_constant_pool_or_embedded_objects(
                        istream.base,
                        cast::<HeapObject, HeapObject, _, _>(target),
                        VirtualInstanceType::EMBEDDED_OBJECT_TYPE,
                    );
                }
            }
            it.next();
        }
    }

    pub unsafe fn record_virtual_context(&self, context: Tagged<Context>) {
        if is_native_context_heap_object(context.base) {
            self.record_object_stats(
                context.base,
                instance_types::NATIVE_CONTEXT_TYPE,
                context.size() as usize,
                ObjectStats::NO_OVER_ALLOCATION,
            );
            if is_weak_array_list(context.retained_maps()) {
                self.record_simple_virtual_object_stats(
                    context.base,
                    cast::<WeakArrayList, Object, _, Tagged<WeakArrayList>>(context.retained_maps()).base,
                    VirtualInstanceType::RETAINED_MAPS_TYPE,
                );
            }
        } else if context.is_function_context() {
            self.record_object_stats(
                context.base,
                instance_types::FUNCTION_CONTEXT_TYPE,
                context.size() as usize,
                ObjectStats::NO_OVER_ALLOCATION,
            );
        } else {
            self.record_simple_virtual_object_stats(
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
    pub live_collector: Ptr<ObjectStatsCollectorImpl>,
    pub dead_collector: Ptr<ObjectStatsCollectorImpl>,
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<NonAtomicMarkingState>,
    pub phase: ObjectStatsCollectorImplPhase,
}

impl ObjectStatsVisitor {
    #[inline]
    pub unsafe fn new(
        heap: Ptr<Heap>,
        live_collector: Ptr<ObjectStatsCollectorImpl>,
        dead_collector: Ptr<ObjectStatsCollectorImpl>,
        phase: ObjectStatsCollectorImplPhase,
    ) -> Self {
        Self { live_collector, dead_collector, heap, marking_state: heap.non_atomic_marking_state(), phase }
    }

    #[inline]
    pub unsafe fn visit(&self, obj: TaggedHeapObject) {
        if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(self.heap, self.marking_state, obj) {
            self.live_collector.collect_statistics(obj, self.phase, CollectFieldStats::Yes);
        } else {
            self.dead_collector.collect_statistics(obj, self.phase, CollectFieldStats::No);
        }
    }
}

pub unsafe fn iterate_heap(heap: Ptr<Heap>, visitor: Ptr<ObjectStatsVisitor>) {
    // We don't perform a GC while collecting object stats but need this scope for
    // the nested SafepointScope inside CombinedHeapObjectIterator.
    rt::object!(iterator = CombinedHeapObjectIterator::construct(heap, HeapObjectsFiltering::NoFiltering));
    let mut obj = iterator.next();
    while !obj.is_null() {
        'next: {
            if is_inaccessible(obj) {
                break 'next;
            }
            visitor.visit(obj);
        }
        obj = iterator.next();
    }
}

impl ObjectStatsCollector {
    /// Collects type information of live and dead objects. Requires mark bits to
    /// be present.
    pub unsafe fn collect(&self) {
        rt::object!(live_collector = ObjectStatsCollectorImpl::construct(self.heap, self.live));
        rt::object!(dead_collector = ObjectStatsCollectorImpl::construct(self.heap, self.dead));
        live_collector.collect_global_statistics();
        for i in 0..ObjectStatsCollectorImpl::NUMBER_OF_PHASES {
            let mut visitor = ObjectStatsVisitor::new(
                self.heap,
                live_collector,
                dead_collector,
                ObjectStatsCollectorImplPhase::from_raw(i as u32),
            );
            iterate_heap(self.heap, visitor.p());
        }
    }
}
